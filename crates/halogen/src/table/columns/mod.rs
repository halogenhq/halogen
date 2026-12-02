//! Table columns, one module per column type.

pub mod badge_column;
pub mod boolean_column;
mod color;
pub mod date_column;
pub mod text_column;

pub use color::Color;
