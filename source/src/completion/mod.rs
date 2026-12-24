//! Lightweight C/C++ completion with signatures and short descriptions.
use crate::settings::{CustomCompletion, Settings};
use crate::symbols;
use eframe::egui;
use std::collections::HashSet;

mod context;
mod data;
mod matching;
mod popup;
mod suggest;
#[cfg(test)]
mod tests;
mod text;
mod types;

use data::*;
use matching::*;
use text::*;

pub use context::{context_at, CompletionContext, ContextKind, IncludeDelim};
pub use matching::matched_char_indices;
pub use popup::item_layout_job;
pub use suggest::suggest_in_context_with_settings;
#[cfg(test)]
pub use suggest::{suggest, suggest_in_context};
pub use text::{identifier_before, in_comment_or_string};
pub use types::{Completion, Kind};
