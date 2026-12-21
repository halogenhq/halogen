//! The samples of docs/panels, included by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, http, models, policies, warehouse};

pub mod branding;
pub mod collaboration;
pub mod command_palette;
pub mod configuration;
pub mod index;
pub mod languages;
pub mod navigation;
pub mod notifications;
pub mod pages;
pub mod realtime;
