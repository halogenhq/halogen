//! The samples of docs/users-and-access that run as tests or declare items that
//! Laravel Rust discovers, which the pages include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

mod authorization;
mod company_login;
mod impersonation;
mod index;
mod login;
mod mfa;
mod password_reset;
mod profile;
mod registration;
mod social_login;
