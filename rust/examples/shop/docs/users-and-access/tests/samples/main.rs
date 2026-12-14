//! The samples of docs/rust/users-and-access that run as tests or declare items that
//! Laravel for Rust discovers, which the pages include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

mod email_change;
mod email_verification;
mod guest_access;
mod impersonation;
mod mfa;
mod panel_access;
mod password_confirmation;
mod registration;
