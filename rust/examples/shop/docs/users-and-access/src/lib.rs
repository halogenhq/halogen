//! The samples of docs/users-and-access, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, billing, http, models, policies};

pub mod authorization;
pub mod company_login;
pub mod impersonation;
pub mod index;
pub mod login;
pub mod mfa;
pub mod password_reset;
#[path = "policies.rs"]
pub mod policies_page;
pub mod profile;
pub mod registration;
pub mod social_login;
pub mod tenancy;
pub mod tenant_pages;
