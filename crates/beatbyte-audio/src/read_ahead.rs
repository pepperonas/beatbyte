//! Bounded PCM read-ahead: file I/O and decoding never run on the device thread.
use std::{sync::mpsc, time::Duration};

use rodio::Source;

const BLOCK_MS: usize = 20;
const BLOCKS: usize = 12;

enum Command {
    Fill(Vec<f32>),
    Seek(Duration, mpsc::Sender<Result<(), rodio::source::SeekError>>),
}

pub(crate) struct ReadAhead {
    commands: mpsc::Sender<Command>,
    ready: mpsc::Receiver<Vec<f32>>,
    block: Vec<f32>,
    cursor: usize,
    block_samples: usize,
    channels: rodio::ChannelCount,
    rate: rodio::SampleRate,
    duration: Option<Duration>,
    ended: bool,
}

impl ReadAhead {
    pub(crate) fn new(mut source: impl Source + Send + 'static) -> std::io::Result<Self> {
        let channels = source.channels();
        let rate = source.sample_rate();
        let duration = source.total_duration();
        let block_samples =
            (rate.get() as usize * BLOCK_MS / 1000).max(1) * usize::from(channels.get());
        let (commands, requests) = mpsc::channel();
        let (completed, ready) = mpsc::channel();
        std::thread::Builder::new()
            .name("beatbyte-decode".into())
            .spawn(move || {
                while let Ok(command) = requests.recv() {
                    match command {
                        Command::Fill(mut block) => {
                            block.clear();
                            block.extend(source.by_ref().take(block_samples));
                            if completed.send(block).is_err() {
                                break;
                            }
                        }
                        Command::Seek(position, reply) => {
                            let _ = reply.send(source.try_seek(position));
                        }
                    }
                }
            })?;
        let mut buffered = Self {
            commands,
            ready,
            block: Vec::new(),
            cursor: 0,
            block_samples,
            channels,
            rate,
            duration,
            ended: false,
        };
        buffered.prime();
        Ok(buffered)
    }

    // Preloads before playback, and again when the device requests a seek.
    fn prime(&mut self) {
        for _ in 0..BLOCKS {
            let _ = self
                .commands
                .send(Command::Fill(Vec::with_capacity(self.block_samples)));
        }
        // Wait for the entire read-ahead window, not just its first block.
        let mut initial = Vec::with_capacity(self.block_samples * BLOCKS);
        for _ in 0..BLOCKS {
            if let Ok(block) = self.ready.recv() {
                initial.extend(block);
            }
        }
        self.ended = initial.is_empty();
        self.block = initial;
        self.cursor = 0;
        // Keep the worker ahead while the initial window plays.
        for _ in 0..BLOCKS {
            let _ = self
                .commands
                .send(Command::Fill(Vec::with_capacity(self.block_samples)));
        }
    }
}

impl Iterator for ReadAhead {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.ended {
            return None;
        }
        if self.cursor == self.block.len() {
            let mut recycled = std::mem::take(&mut self.block);
            recycled.clear();
            let _ = self.commands.send(Command::Fill(recycled));
            self.block = self.ready.recv().ok()?;
            self.cursor = 0;
            if self.block.is_empty() {
                self.ended = true;
                return None;
            }
        }
        let sample = self.block[self.cursor];
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for ReadAhead {
    fn current_span_len(&self) -> Option<usize> {
        None // File playback keeps its channel count and sample rate.
    }
    fn channels(&self) -> rodio::ChannelCount {
        self.channels
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.duration
    }
    fn try_seek(&mut self, position: Duration) -> Result<(), rodio::source::SeekError> {
        let (reply, result) = mpsc::channel();
        let unavailable = || rodio::source::SeekError::NotSupported {
            underlying_source: "decoder worker unavailable",
        };
        self.commands
            .send(Command::Seek(position, reply))
            .map_err(|_| unavailable())?;
        let seek = result.recv().map_err(|_| unavailable())?;
        // Even a refused seek leaves the decoder ahead of the consumer. Preserve
        // queued PCM in that case so playback continues at its original position.
        seek?;
        while self.ready.try_recv().is_ok() {}
        self.prime();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    fn source(data: Vec<f32>) -> SamplesBuffer {
        SamplesBuffer::new(
            2.try_into().expect("stereo"),
            48_000.try_into().expect("sample rate"),
            data,
        )
    }

    #[test]
    fn read_ahead_preserves_stereo_samples_and_duration_across_blocks() {
        for count in [0, 2, 1920, 70_002] {
            let samples: Vec<_> = (0..count).map(|i| i as f32).collect();
            let input = source(samples.clone());
            let duration = input.total_duration();
            let output = ReadAhead::new(input).expect("decoder worker");
            assert_eq!(output.channels().get(), 2);
            assert_eq!(output.sample_rate().get(), 48_000);
            assert_eq!(output.total_duration(), duration);
            assert_eq!(output.collect::<Vec<_>>(), samples);
        }
    }

    #[test]
    fn decoding_runs_only_on_the_worker() {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = calls.clone();
        let input =
            source(vec![0.25; 96_000]).periodic_access(Duration::from_millis(1), move |_| {
                assert_eq!(std::thread::current().name(), Some("beatbyte-decode"));
                observed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        let output = ReadAhead::new(input).expect("decoder worker");
        assert_eq!(output.count(), 96_000);
        assert!(calls.load(std::sync::atomic::Ordering::Relaxed) > 100);
    }

    #[test]
    fn cached_audio_continues_while_the_decoder_is_stalled() {
        let (stalled, started) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let mut calls = 0;
        let input =
            source(vec![0.25; 96_000]).periodic_access(Duration::from_millis(20), move |_| {
                if calls == 26 {
                    stalled.send(()).expect("report stall");
                    resume
                        .recv_timeout(Duration::from_secs(3))
                        .expect("resume decoder");
                }
                calls += 1;
            });
        let mut output = ReadAhead::new(input).expect("decoder worker");
        // Consume enough to request refills and stall the decoder beyond its
        // initial window. Previously these decoder pauses blocked the device.
        let consumed = output.block_samples * (BLOCKS + 3);
        assert_eq!(output.by_ref().take(consumed).count(), consumed);
        started
            .recv_timeout(Duration::from_secs(1))
            .expect("decoder stalled");
        let block_samples = output.block_samples;
        assert!(output.by_ref().take(block_samples).all(|x| x == 0.25));
        release.send(()).expect("release decoder");
        assert_eq!(output.count(), 96_000 - consumed - block_samples);
    }

    #[test]
    fn file_formats_remain_sample_exact() {
        let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        for name in ["tone.wav", "tone.mp3", "tone.m4a", "tone.flac", "tone.ogg"] {
            let path = fixtures.join(name);
            let expected: Vec<_> = crate::playback::open_trimmed(&path)
                .expect("fixture decoder")
                .collect();
            let output =
                ReadAhead::new(crate::playback::open_trimmed(&path).expect("fixture decoder"))
                    .expect("decoder worker");
            assert_eq!(output.collect::<Vec<_>>(), expected, "{name}");
        }
    }

    #[test]
    fn seeking_discards_prefetched_audio_and_can_restart_after_eof() {
        let samples: Vec<_> = (0..96_000).map(|i| i as f32).collect();
        let mut output = ReadAhead::new(source(samples)).expect("decoder worker");
        assert_eq!(output.next(), Some(0.0));
        output
            .try_seek(Duration::from_millis(500))
            .expect("seek forward");
        assert_eq!(output.next(), Some(48_000.0));
        assert_eq!(output.by_ref().count(), 47_999);
        output.try_seek(Duration::ZERO).expect("rewind");
        assert_eq!(output.next(), Some(0.0));
    }
}
