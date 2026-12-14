//! The samples of docs/rust/getting-started, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod development;
pub mod index;
pub mod installation;
pub mod quickstart;
