//! The samples of docs/rust/integrations, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies, translations};

pub mod access;
pub mod assistant;
pub mod http_api;
pub mod mcp_server;
pub mod oauth;
pub mod providers;
pub mod screens;
