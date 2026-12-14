//! The samples of docs/rust/layouts, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod compose;
pub mod content;
pub mod fused_group;
pub mod grid_and_flex;
pub mod section_and_fieldset;
pub mod tabs;
pub mod wizard;
