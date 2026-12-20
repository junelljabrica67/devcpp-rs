//! Data-only models shared by the UI, config and compiler layers.

/// Module color.
pub mod color;
/// Module editor settings.
pub mod editor_settings;
/// Module syntax style.
pub mod syntax_style;
/// Module theme.
pub mod theme;

pub use color::*;
pub use editor_settings::*;
pub use syntax_style::*;
pub use theme::*;
