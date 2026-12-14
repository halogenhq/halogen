//! The samples of docs/rust/forms' field pages from file upload to builder, which the
//! pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod builder;
pub mod code_editor;
pub mod file_upload;
pub mod key_value;
pub mod markdown_editor;
pub mod repeater;
pub mod rich_editor;
pub mod tags_input;
