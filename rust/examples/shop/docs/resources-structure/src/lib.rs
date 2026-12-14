//! The samples of docs/rust/resources' labels and URLs, simple and nested resources,
//! relation managers, record pages, linking and widgets, which the pages include by
//! region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod labels_and_urls;
pub mod linking;
pub mod nested_resources;
pub mod record_pages;
pub mod relation_managers;
pub mod simple_resources;
pub mod widgets;
