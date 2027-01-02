//! The samples of docs/panels, included by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{events, models};

mod collaboration;
mod index;
mod notifications;
mod pages;
mod realtime;
