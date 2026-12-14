//! The samples of docs/rust/users-and-access, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod customize_auth_pages;
pub mod email_change;
pub mod email_verification;
pub mod guest_access;
pub mod impersonation;
pub mod index;
pub mod login;
pub mod mfa;
pub mod panel_access;
pub mod password_confirmation;
pub mod password_reset;
// The page's module takes another name: the samples name Shop's `policies` module as
// `crate::policies`.
#[path = "policies.rs"]
pub mod policies_page;
pub mod profile;
pub mod registration;
pub mod social_login;
