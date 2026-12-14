//! The Rust edition's test samples and the samples that declare discovered items, which
//! the pages include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, events, models, stores};

mod actions;
mod concepts;
mod deployment;
mod extending;
mod forms;
mod getting_started;
mod infolists;
mod layouts;
mod notifications;
mod realtime;
mod reference;
mod resources;
mod tables;
mod testing;
mod tutorial;
mod upgrade;
mod users_and_access;
mod widgets;
