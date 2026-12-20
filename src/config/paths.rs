//! Filesystem path probes used by settings UI without direct file I/O.

use std::path::Path;

/// Returns true when `path` exists and is a directory.
pub fn is_dir(path: &str) -> bool {
    Path::new(path).is_dir()
}
