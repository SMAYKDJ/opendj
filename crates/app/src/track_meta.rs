//! Track metadata helpers — normalisation and matching, extracted from the
//! former Spotify module.

/// The key of the liked-songs list.
pub const LIKED: &str = "liked";

/// Keys starting with this are a catalog search for the rest.
pub const SEARCH: &str = "search:";

/// A streaming-service playlist.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playlist {
    /// The service's playlist id, or [`LIKED`].
    pub key: String,
    pub name: String,
    pub total: usize,
    /// What changes whenever the playlist's tracks change, or empty when
    /// the service gives nothing like it.
    pub version: String,
}

/// A track as returned by a streaming service.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamTrack {
    /// The service's track id; empty for the DJ's own local files.
    pub id: String,
    /// The track's page on the service, or a search for it.
    pub page: String,
    /// The recording's ISRC, when the service knows it.
    pub isrc: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: String,
    pub duration: f64,
    /// The tempo and key the service gives; empty otherwise.
    pub bpm: f64,
    pub key: String,
}

impl StreamTrack {
    pub fn artist(&self) -> String {
        self.artists.join(", ")
    }

    /// What a match set by hand is saved under.
    pub fn match_key(&self) -> String {
        if self.id.is_empty() {
            format!(
                "local:{}|{}",
                normalize(&self.artist()),
                normalize(&self.title)
            )
        } else {
            self.id.clone()
        }
    }
}

/// Lower-case letters and digits only, so "Song - Extended Mix" and
/// "Song (Extended Mix)" compare equal.
pub fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// An ISRC as letters and digits in upper case, so "US-RC1-76-07839" and
/// "usrc17607839" compare equal. Empty unless it has 12 characters.
pub fn normalize_isrc(s: &str) -> String {
    let s: String = s
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if s.len() == 12 {
        s
    } else {
        String::new()
    }
}

/// Whether a collection track with this (normalized) title and artist is the
/// streaming track.
pub fn matches(track: &StreamTrack, title: &str, artist: &str) -> bool {
    let want = normalize(&track.title);
    if want.is_empty() {
        return false;
    }
    track.artists.iter().map(|a| normalize(a)).any(|a| {
        !a.is_empty()
            && ((title == want && artist.contains(&a))
                || (artist.is_empty() && title == format!("{a}{want}")))
    })
}

// ---------------------------------------------------------------------------
// Stubs kept for code that references the former spotify module's types.
// With STREAMS = [] this code never runs, but it must compile.
// ---------------------------------------------------------------------------

use std::sync::mpsc::{channel, Receiver, Sender};

/// A track to put in a playlist: its id on the service when known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    pub id: String,
    pub isrc: String,
    pub artist: String,
    pub title: String,
    pub duration: f64,
}

impl Wanted {
    pub fn name(&self) -> String {
        if self.artist.is_empty() {
            self.title.clone()
        } else {
            format!("{} – {}", self.artist, self.title)
        }
    }
}

/// An artist or album a catalog search found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hit {
    pub key: String,
    pub name: String,
    pub by: String,
    pub picture: String,
    pub count: usize,
}

/// What a catalog search found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hits {
    pub artists: Vec<Hit>,
    pub albums: Vec<Hit>,
    pub tracks: Vec<(StreamTrack, String)>,
}

/// Messages sent to a streaming-service worker (stub — no workers exist).
pub enum Request {
    Connect(String),
    Tracks(String),
    Lookup(Vec<String>),
    Playlists,
    Export {
        list: i64,
        name: String,
        description: String,
        tracks: Vec<Wanted>,
    },
    Disconnect,
    Catalog(crate::sources::Catalog),
    Search(String),
    Artist(String),
}

/// Messages from a streaming-service worker (stub — no workers exist).
pub enum Event {
    Status(String),
    SignInFailed(String),
    Connected { user: String, playlists: Vec<Playlist> },
    Tracks { key: String, tracks: Vec<StreamTrack> },
    TracksFailed { key: String, error: String },
    Found(Vec<StreamTrack>),
    Exported { list: i64, url: String, added: usize, missing: Vec<String> },
    ExportFailed { list: i64, error: String },
    Disconnected,
    Searched { words: String, hits: Hits },
}

/// A streaming-service handle (stub — sends to a channel that is never read).
pub struct Service {
    requests: Sender<Request>,
    events: Receiver<Event>,
    pub client_id: String,
}

impl Service {
    /// Returns a disconnected stub — used only when STREAMS is empty.
    pub fn spotify() -> Self {
        let (requests, _rx) = channel();
        let (_tx, events) = channel();
        Self { requests, events, client_id: String::new() }
    }

    pub fn send(&self, r: Request) {
        let _ = self.requests.send(r);
    }

    pub fn poll(&self) -> Vec<Event> {
        self.events.try_iter().collect()
    }
}

/// Opens `url` in the system browser.
pub fn open_in_browser(url: &str) -> bool {
    if cfg!(windows) {
        return std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .is_ok();
    }
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(opener).arg(url).spawn().is_ok()
}
