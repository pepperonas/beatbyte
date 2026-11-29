//! How long a catalogue says a song is.
//!
//! The song search asks before it fetches anything: with the length a
//! recording of the wrong edit — a live take, an extended mix — is
//! rejected on its metadata and never downloaded.
//!
//! The catalogue is lrclib.net. **No account, no key, no
//! configuration**: it is anonymous, and only the artist and the title
//! leave the machine. Only the entry's `duration` is read; the words it
//! also carries are not, since 0.20.0 took lyrics out of the game.

// The length rule lives in the chart crate, where the metadata
// catalogue and the offline tool reach it too. Re-exported so this
// module reads as the place it is used.
pub use beatbyte_chart::catalogue::duration_fits;

/// How long a request may take before it is given up on.
const TIMEOUT_S: u64 = 10;

/// How long the catalogue thinks this song is.
///
/// `None` when the catalogue has no entry or cannot be reached, which
/// simply means length cannot decide.
///
/// Blocking — call it off the frame thread.
#[must_use]
pub fn catalogue_duration(artist: &str, title: &str) -> Option<f64> {
    if artist.trim().is_empty() || title.trim().is_empty() {
        return None;
    }
    let response = ureq::get("https://lrclib.net/api/get")
        .query("artist_name", artist.trim())
        .query("track_name", title.trim())
        .timeout(std::time::Duration::from_secs(TIMEOUT_S))
        .call()
        .ok()?;
    let body = response.into_string().ok()?;
    duration_in(&body)
}

/// The `duration` of a catalogue answer, in seconds. Pure — tested.
#[must_use]
pub fn duration_in(body: &str) -> Option<f64> {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()?
        .get("duration")
        .and_then(serde_json::Value::as_f64)
}

#[cfg(test)]
mod tests {
    use super::duration_in;

    #[test]
    fn the_length_is_read_and_everything_else_is_left_alone() {
        let body = r#"{"id":1,"trackName":"Song","duration":213.0,"syncedLyrics":"[00:01.00]la"}"#;
        assert_eq!(duration_in(body), Some(213.0));
        // No entry, no length, not JSON: length cannot decide.
        assert_eq!(duration_in(r#"{"code":404,"name":"TrackNotFound"}"#), None);
        assert_eq!(duration_in(r#"{"duration":"long"}"#), None);
        assert_eq!(duration_in("<html>"), None);
    }
}
