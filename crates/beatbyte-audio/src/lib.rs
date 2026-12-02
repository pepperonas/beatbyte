//! # beatbyte-audio
//!
//! Audio infrastructure for BeatByte: decoding user-provided music,
//! playback with an accurate song clock, and the music-analysis
//! pipeline (BPM, beats, onsets, energy) that feeds automatic chart
//! generation.
//!
//! This crate is engine-free. Playback owns the audio device threads
//! (rodio); everything else is pure and deterministic:
//!
//! - [`decode`] — audio file → mono sample buffer (untrusted input)
//! - [`analysis`] — samples → [`beatbyte_core::music::SongAnalysis`]
//! - [`clock`] — the authoritative, testable song timeline
//! - [`playback`] — rodio wrapper (play/pause/seek/position)
//! - [`priming`] — the encoder delay a container declares, so both
//!   decode paths skip it
//! - [`resample`] — windowed-sinc rate conversion (the models want 16 kHz)
//! - [`synth`] — deterministic signal synthesis (tests, demo material)
//! - [`demo`] — the original, fully synthesized bundled demo song
//! - [`listen`] — the machine's own audio input, reduced to a level
//!   and a tempo for the stage monitors; nothing is kept or sent
//!
//! Architecture: see ADR-0005 and `docs/audio/analysis.md`.

pub mod analysis;
pub mod clock;
pub mod decode;
pub mod demo;
pub mod eval;
pub mod features;
pub mod listen;
pub mod loudness;
pub mod mark;
pub mod mic;
pub mod pitch;
pub mod playback;
pub mod priming;
pub mod quality;
mod read_ahead;
pub mod resample;
pub mod separate;
pub mod singing;
pub mod stems;
pub mod synth;
/// Time-preserving whammy-bar pitch modulation.
pub mod whammy;

pub use analysis::{Analyzer, AnalyzerConfig, SpectralAnalyzer};
pub use clock::SongClock;
pub use decode::{
    AudioData, Channels, DecodeError, Tags, decode_file, decode_file_channels, read_genre,
    read_tags, wav_bytes_mono16, wav_bytes16, write_wav_mono16, write_wav16,
};
pub use playback::{MusicPlayer, PlaybackError};

/// The crate version, kept in sync with the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
