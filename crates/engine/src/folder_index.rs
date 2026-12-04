//! What openDJ already knows about the files of a folder, kept so listing
//! the folder again opens none of them.
//!
//! Reading a file's tags means opening it, and on Google Drive, iCloud
//! Drive, Dropbox and the like opening a file that lives only in the cloud
//! downloads it. So each folder's tags (and, once a file is analysed, its
//! tempo and key) are kept in an index, matched to each file by name, size
//! and modification time, which the cloud drive gives without downloading:
//!
//! - always in openDJ's cache folder (`folder-index/<hash>.json`), and
//! - for folders on a cloud drive, also next to the music, in
//!   `.opendj-index.json`, which syncs with it, so another computer (or this
//!   one after a fresh install) lists the folder at once too.
//!
//! When [`set_tracklist`] turns it on, a folder on a cloud drive also gets a
//! `_tracklist.md` (a table of its tracks, for reading in Obsidian or any
//! Markdown app). openDJ never reads it back.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use serde_json::{json, Map, Value};

use crate::track::{Source, Track};

/// The index file kept next to the music on a cloud drive.
pub const SIDECAR: &str = ".opendj-index.json";
/// The Markdown list of a folder's tracks, when [`set_tracklist`] is on.
pub const TRACKLIST: &str = "_tracklist.md";

const FORMAT: u64 = 1;

static TRACKLIST_ON: AtomicBool = AtomicBool::new(false);
/// One writer at a time, so the files thread and analysis don't lose each
/// other's entries.
static WRITING: Mutex<()> = Mutex::new(());

/// Whether folders on a cloud drive get a `_tracklist.md`.
pub fn set_tracklist(on: bool) {
    TRACKLIST_ON.store(on, Ordering::Relaxed);
}

pub fn tracklist_on() -> bool {
    TRACKLIST_ON.load(Ordering::Relaxed)
}

/// A file's size and modification time (whole seconds, which cloud drives
/// keep from one computer to the next), read without opening it.
pub fn stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = fs::metadata(path).ok()?;
    let secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    Some((meta.len(), secs))
}

/// The top of the cloud drive `path` is on, and `path` within it, for
/// folders synced by Google Drive, Dropbox, OneDrive, iCloud Drive and the
/// like; None elsewhere.
pub fn cloud_root(path: &Path) -> Option<(PathBuf, PathBuf)> {
    cloud_root_in(&crate::paths::home_dir()?, path)
}

/// [`cloud_root`] with Home given.
pub fn cloud_root_in(home: &Path, path: &Path) -> Option<(PathBuf, PathBuf)> {
    let split = |root: PathBuf| -> Option<(PathBuf, PathBuf)> {
        let rel = path.strip_prefix(&root).ok()?.to_path_buf();
        (!rel.as_os_str().is_empty()).then_some((root, rel))
    };
    if cfg!(target_os = "macos") || cfg!(test) {
        let icloud = home.join("Library/Mobile Documents/com~apple~CloudDocs");
        if path.starts_with(&icloud) {
            return split(icloud);
        }
        let storage = home.join("Library/CloudStorage");
        if let Ok(rel) = path.strip_prefix(&storage) {
            // CloudStorage/<account>/<top>: "My Drive" ("Meu Drive") on
            // Google Drive, where files can be written; shared drives are a
            // level further down ("Shared drives/<name>").
            let mut parts = rel.iter();
            let account = parts.next()?;
            let mut root = storage.join(account);
            if let Some(top) = parts.next() {
                let shared = top.to_string_lossy().to_lowercase();
                root.push(top);
                if shared.contains("shared") || shared.contains("compartilhad") {
                    root.push(parts.next()?);
                }
                if path == root {
                    return None;
                }
            }
            return split(root);
        }
    }
    if !cfg!(target_os = "macos") {
        for name in [
            "Dropbox",
            "Google Drive",
            "OneDrive",
            "pCloudDrive",
            "Nextcloud",
            "MEGA",
        ] {
            let root = home.join(name);
            if path.starts_with(&root) {
                return split(root);
            }
        }
    }
    None
}

/// What is kept about one file.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub size: u64,
    pub mtime: u64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub rating: u8,
    pub bpm: f64,
    pub key: String,
    pub duration: f64,
    pub year: String,
    pub label: String,
    pub comment: String,
    pub grouping: String,
    pub remix: String,
    pub remixer: String,
    pub composer: String,
    pub isrc: String,
    pub track_number: u32,
    pub disc_number: u32,
    /// The tempo and key came from openDJ's analysis.
    pub analysed: bool,
}

impl Entry {
    pub fn of(track: &Track, size: u64, mtime: u64) -> Self {
        let i = &track.info;
        Entry {
            size,
            mtime,
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: track.album.clone(),
            genre: track.genre.clone(),
            rating: track.rating,
            bpm: track.bpm,
            key: track.key.clone(),
            duration: track.duration,
            year: i.year.clone(),
            label: i.label.clone(),
            comment: i.comment.clone(),
            grouping: i.grouping.clone(),
            remix: i.remix.clone(),
            remixer: i.remixer.clone(),
            composer: i.composer.clone(),
            isrc: i.isrc.clone(),
            track_number: i.track_number,
            disc_number: i.disc_number,
            analysed: false,
        }
    }

    /// The track as `read_track` would have read it.
    pub fn track(&self, id: usize, path: &Path) -> Track {
        let mut t = Track {
            id,
            artist: self.artist.clone(),
            title: self.title.clone(),
            album: self.album.clone(),
            genre: self.genre.clone(),
            rating: self.rating,
            bpm: self.bpm,
            key: self.key.clone(),
            duration: self.duration,
            first_beat: 0.0,
            source: Source::File(path.to_path_buf()),
            waveform: Default::default(),
            audio: None,
            cover: None,
            grid: Default::default(),
            info: Default::default(),
        };
        if t.title.is_empty() {
            t.title = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        let i = &mut t.info;
        i.year = self.year.clone();
        i.label = self.label.clone();
        i.comment = self.comment.clone();
        i.grouping = self.grouping.clone();
        i.remix = self.remix.clone();
        i.remixer = self.remixer.clone();
        i.composer = self.composer.clone();
        i.isrc = self.isrc.clone();
        i.track_number = self.track_number;
        i.disc_number = self.disc_number;
        if !self.key.is_empty() {
            i.key_detected = Some(self.analysed);
        }
        t
    }

    fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("size".into(), json!(self.size));
        m.insert("mtime".into(), json!(self.mtime));
        let mut text = |k: &str, v: &str| {
            if !v.is_empty() {
                m.insert(k.into(), json!(v));
            }
        };
        text("title", &self.title);
        text("artist", &self.artist);
        text("album", &self.album);
        text("genre", &self.genre);
        text("key", &self.key);
        text("year", &self.year);
        text("label", &self.label);
        text("comment", &self.comment);
        text("grouping", &self.grouping);
        text("remix", &self.remix);
        text("remixer", &self.remixer);
        text("composer", &self.composer);
        text("isrc", &self.isrc);
        if self.rating > 0 {
            m.insert("rating".into(), json!(self.rating));
        }
        if self.bpm > 0.0 {
            m.insert("bpm".into(), json!((self.bpm * 1000.0).round() / 1000.0));
        }
        if self.duration > 0.0 {
            m.insert(
                "duration".into(),
                json!((self.duration * 1000.0).round() / 1000.0),
            );
        }
        if self.track_number > 0 {
            m.insert("track_number".into(), json!(self.track_number));
        }
        if self.disc_number > 0 {
            m.insert("disc_number".into(), json!(self.disc_number));
        }
        if self.analysed {
            m.insert("analysed".into(), json!(true));
        }
        Value::Object(m)
    }

    fn from_json(v: &Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        let f = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        Some(Entry {
            size: v.get("size")?.as_u64()?,
            mtime: v.get("mtime")?.as_u64()?,
            title: s("title"),
            artist: s("artist"),
            album: s("album"),
            genre: s("genre"),
            rating: n("rating").min(5) as u8,
            bpm: f("bpm"),
            key: s("key"),
            duration: f("duration"),
            year: s("year"),
            label: s("label"),
            comment: s("comment"),
            grouping: s("grouping"),
            remix: s("remix"),
            remixer: s("remixer"),
            composer: s("composer"),
            isrc: s("isrc"),
            track_number: n("track_number") as u32,
            disc_number: n("disc_number") as u32,
            analysed: v.get("analysed").and_then(Value::as_bool).unwrap_or(false),
        })
    }
}

/// One folder's index: its files by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    pub files: HashMap<String, Entry>,
}

impl Index {
    /// The entry for `name`, if it was made from the file as it is now.
    pub fn get(&self, name: &str, size: u64, mtime: u64) -> Option<&Entry> {
        self.files
            .get(name)
            .filter(|e| e.size == size && e.mtime == mtime)
    }

    pub fn to_json(&self) -> String {
        let mut names: Vec<&String> = self.files.keys().collect();
        names.sort();
        let mut files = Map::new();
        for n in names {
            files.insert(n.clone(), self.files[n].to_json());
        }
        let v = json!({ "format": FORMAT, "app": "openDJ", "files": files });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        if v.get("format")?.as_u64()? != FORMAT {
            return None;
        }
        let files = v
            .get("files")?
            .as_object()?
            .iter()
            .filter_map(|(k, e)| Some((k.clone(), Entry::from_json(e)?)))
            .collect();
        Some(Index { files })
    }

    /// Adds what `other` knows and this doesn't (or knows of an older file).
    fn merge(&mut self, other: Index) {
        for (name, e) in other.files {
            match self.files.get(&name) {
                Some(mine) if mine.mtime > e.mtime => {}
                Some(mine) if mine.mtime == e.mtime && (mine.analysed || !e.analysed) => {}
                _ => {
                    self.files.insert(name, e);
                }
            }
        }
    }

    /// The folder's tracks as a Markdown page with a table, sorted by name.
    pub fn markdown(&self, folder: &str) -> String {
        let mut names: Vec<&String> = self.files.keys().collect();
        names.sort_by_key(|n| n.to_lowercase());
        let cell = |s: &str| s.replace('|', "\\|").replace('\n', " ");
        let mut out = format!(
            "---\nfolder: \"{}\"\ntracks: {}\ngenerator: openDJ\n---\n\n# {}\n\n\
             | # | Título | Artista | BPM | Tom | Duração | Arquivo |\n\
             |---|---|---|---|---|---|---|\n",
            folder.replace('"', "'"),
            names.len(),
            cell(folder)
        );
        for (i, n) in names.iter().enumerate() {
            let e = &self.files[*n];
            let bpm = if e.bpm > 0.0 {
                format!("{:.1}", e.bpm)
            } else {
                String::new()
            };
            let len = if e.duration > 0.0 {
                let s = e.duration.round() as u64;
                format!("{}:{:02}", s / 60, s % 60)
            } else {
                String::new()
            };
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} |\n",
                i + 1,
                cell(&e.title),
                cell(&e.artist),
                bpm,
                cell(&e.key),
                len,
                cell(n)
            ));
        }
        out
    }
}

/// Where the cache folder keeps `dir`'s index.
fn local_file(dir: &Path) -> Option<PathBuf> {
    // FNV-1a, as the analysis cache names its entries.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in dir.as_os_str().as_encoded_bytes() {
        h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    Some(
        crate::cache::cache_dir()?
            .join("folder-index")
            .join(format!("{h:016x}.json")),
    )
}

fn read(file: &Path) -> Option<Index> {
    Index::from_json(&fs::read_to_string(file).ok()?)
}

/// `dir`'s index: the cache folder's, with what the copy next to the music
/// (on a cloud drive) knows besides.
pub fn load(dir: &Path) -> Index {
    let mut index = local_file(dir).and_then(|f| read(&f)).unwrap_or_default();
    if cloud_root(dir).is_some() {
        if let Some(side) = read(&dir.join(SIDECAR)) {
            index.merge(side);
        }
    }
    index
}

fn write_atomic(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, file)
}

/// Keeps `dir`'s index, merged with what is on disk now so nothing another
/// writer added is lost. Failures are ignored: the index only saves time.
pub fn save(dir: &Path, index: &Index) {
    let _one = WRITING.lock();
    let mut all = load(dir);
    all.merge(index.clone());
    // Files gone from the folder leave the index.
    all.files.retain(|name, _| dir.join(name).exists());
    let text = all.to_json();
    if let Some(f) = local_file(dir) {
        let _ = write_atomic(&f, &text);
    }
    if cloud_root(dir).is_some() {
        let side = dir.join(SIDECAR);
        // Only rewrite it when it changes: each write is an upload.
        if fs::read_to_string(&side).ok().as_deref() != Some(text.as_str()) {
            if let Err(e) = write_atomic(&side, &text) {
                eprintln!("can't keep {}: {e}", side.display());
            }
        }
        if tracklist_on() {
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let md = all.markdown(&name);
            let file = dir.join(TRACKLIST);
            if fs::read_to_string(&file).ok().as_deref() != Some(md.as_str()) {
                let _ = write_atomic(&file, &md);
            }
        }
    }
}

/// Notes in `path`'s folder index the tempo, key and length analysis found.
pub fn note_analysis(path: &Path, bpm: f64, key: &str, duration: f64) {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return;
    };
    let name = name.to_string_lossy().into_owned();
    let Some((size, mtime)) = stamp(path) else {
        return;
    };
    let index = load(dir);
    let entry = match index
        .files
        .get(&name)
        .filter(|e| e.size == size && e.mtime == mtime)
    {
        Some(e) => e.clone(),
        // Not listed yet: its tags are read (it's on disk, being analysed).
        None => Entry::of(&crate::scan::read_track(0, path), size, mtime),
    };
    let mut entry = entry;
    if bpm > 0.0 {
        entry.bpm = bpm;
    }
    if !key.is_empty() {
        entry.key = key.to_string();
    }
    if duration > 0.0 {
        entry.duration = duration;
    }
    entry.analysed = true;
    let mut one = Index::default();
    one.files.insert(name, entry);
    save(dir, &one);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(mtime: u64) -> Entry {
        let t = Track {
            id: 0,
            artist: "Artist | Two".into(),
            title: "Song".into(),
            album: String::new(),
            genre: "Techno".into(),
            rating: 3,
            bpm: 128.0,
            key: "8A".into(),
            duration: 301.4,
            first_beat: 0.0,
            source: Source::File("/x/song.mp3".into()),
            waveform: Default::default(),
            audio: None,
            cover: None,
            grid: Default::default(),
            info: Default::default(),
        };
        Entry::of(&t, 1000, mtime)
    }

    #[test]
    fn index_round_trips() {
        let mut i = Index::default();
        i.files.insert("song.mp3".into(), entry(5));
        let back = Index::from_json(&i.to_json()).unwrap();
        assert_eq!(back, i);
        assert!(back.get("song.mp3", 1000, 5).is_some());
        assert!(
            back.get("song.mp3", 1000, 6).is_none(),
            "an edited file is read again"
        );
        assert!(back.get("song.mp3", 999, 5).is_none());
    }

    #[test]
    fn entry_makes_the_track() {
        let t = entry(5).track(7, Path::new("/x/song.mp3"));
        assert_eq!((t.id, t.title.as_str(), t.bpm), (7, "Song", 128.0));
        assert_eq!(t.info.key_detected, Some(false));
    }

    #[test]
    fn merge_keeps_newest_and_analysed() {
        let mut a = Index::default();
        a.files.insert("s".into(), entry(5));
        let mut b = Index::default();
        let mut analysed = entry(5);
        analysed.analysed = true;
        b.files.insert("s".into(), analysed.clone());
        a.merge(b);
        assert!(a.files["s"].analysed);
        let mut old = Index::default();
        old.files.insert("s".into(), entry(4));
        a.merge(old);
        assert_eq!(a.files["s"].mtime, 5);
    }

    #[test]
    fn markdown_escapes_cells() {
        let mut i = Index::default();
        i.files.insert("song.mp3".into(), entry(5));
        let md = i.markdown("Tech House");
        assert!(md.contains("| 1 | Song | Artist \\| Two | 128.0 | 8A | 5:01 | song.mp3 |"));
        assert!(md.starts_with("---\nfolder: \"Tech House\""));
    }

    #[test]
    fn finds_cloud_roots() {
        let home = Path::new("/Users/dj");
        let g = home.join("Library/CloudStorage/GoogleDrive-dj@x.com");
        let (root, rel) = cloud_root_in(home, &g.join("My Drive/Sets/a.mp3")).unwrap();
        assert_eq!(root, g.join("My Drive"));
        assert_eq!(rel, Path::new("Sets/a.mp3"));
        let (root, _) = cloud_root_in(home, &g.join("Shared drives/Crew/Sets/a.mp3")).unwrap();
        assert_eq!(root, g.join("Shared drives/Crew"));
        assert!(cloud_root_in(home, &home.join("Music/a.mp3")).is_none());
        assert!(cloud_root_in(home, &g.join("My Drive")).is_none());
    }
}
