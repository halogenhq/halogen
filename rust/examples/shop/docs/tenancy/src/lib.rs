//! The samples of docs/rust/tenancy, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, billing, models, policies};

// The page's module takes another name: the samples name Shop's `billing` module as
// `crate::billing`.
#[path = "billing.rs"]
pub mod billing_page;
pub mod domains;
pub mod ownership;
pub mod set_up;
pub mod tenant_pages;
