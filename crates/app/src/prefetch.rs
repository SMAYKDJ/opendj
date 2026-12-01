//! Brings down the track the DJ stops on in the browser when it lives only
//! in the cloud (Google Drive, iCloud Drive, Dropbox…), so loading it on a
//! deck a moment later doesn't wait for the download.
//!
//! Only the last track asked for is fetched, and only once the selection
//! has rested on it for a moment, so scrolling through a list downloads
//! nothing.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::Duration;

use opendj_engine::scan::is_cloud_only;

/// How long the selection rests on a track before it is fetched.
const REST: Duration = Duration::from_millis(600);

static WANTED: OnceLock<Sender<PathBuf>> = OnceLock::new();

/// Fetches `path` soon, if it is only in the cloud.
pub fn want(path: &Path) {
    if !is_cloud_only(path) {
        return;
    }
    let tx = WANTED.get_or_init(|| {
        let (tx, rx) = channel::<PathBuf>();
        let _ = std::thread::Builder::new()
            .name("prefetch".into())
            .spawn(move || {
                while let Ok(mut path) = rx.recv() {
                    // The newest wish wins; wait until none comes for a while.
                    loop {
                        match rx.recv_timeout(REST) {
                            Ok(p) => path = p,
                            Err(RecvTimeoutError::Timeout) => break,
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    }
                    if is_cloud_only(&path) {
                        fetch(&path);
                    }
                }
            });
        tx
    });
    let _ = tx.send(path.to_path_buf());
}

/// Reads the whole file, which makes the cloud drive download it.
fn fetch(path: &Path) {
    let Ok(mut file) = std::fs::File::open(path) else {
        return;
    };
    let mut buf = vec![0u8; 1 << 20];
    while matches!(file.read(&mut buf), Ok(n) if n > 0) {}
}
