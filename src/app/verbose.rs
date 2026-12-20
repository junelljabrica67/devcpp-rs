//! Optional verbose diagnostic logging enabled by the `--verbose` flag.

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether verbose diagnostic messages are currently enabled.
static VERBOSE: AtomicBool = AtomicBool::new(false);

/// Enables or disables verbose diagnostic logging.
pub(crate) fn set_verbose(enabled: bool) {
    VERBOSE.store(enabled, Ordering::Relaxed);
}

/// Returns whether verbose diagnostic logging is enabled.
pub(crate) fn enabled() -> bool {
    VERBOSE.load(Ordering::Relaxed)
}

/// Writes one diagnostic stage message to stderr when verbose logging is on.
pub(crate) fn log(stage: &str, detail: impl AsRef<str>) {
    if enabled() {
        eprintln!("[verbose] {stage}: {}", detail.as_ref());
    }
}
