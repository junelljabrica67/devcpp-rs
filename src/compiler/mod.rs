//! Calling gcc/g++, building projects and running programs in a terminal.
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

mod build;
mod makefile;
mod message;
mod run;
#[cfg(test)]
mod tests;

pub use build::*;
pub use makefile::*;
pub use message::*;
pub use run::*;
