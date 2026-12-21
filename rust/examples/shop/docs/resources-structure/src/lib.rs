//! Resource samples included by region in docs/resources.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod labels_and_urls;
pub mod pages;
pub mod record_pages;
pub mod relation_managers;
pub mod widgets;
