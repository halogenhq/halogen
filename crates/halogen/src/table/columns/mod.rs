//! Table columns, one module per column type.

pub(super) mod badge_column;
pub(super) mod boolean_column;
mod color;
pub(super) mod date_column;
pub(super) mod text_column;

pub use color::Color;
