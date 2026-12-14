//! The samples of docs/rust/panels, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, http, models, policies, warehouse};

pub mod branding;
pub mod breadcrumbs;
pub mod clusters;
pub mod colors;
pub mod command_palette;
pub mod configuration;
pub mod errors;
pub mod icons;
pub mod index;
pub mod languages;
pub mod layout;
pub mod middleware;
pub mod multiple_panels;
pub mod navigation;
pub mod time_zones;
pub mod user_menu;
