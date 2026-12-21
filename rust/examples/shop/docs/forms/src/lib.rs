//! Shop samples for docs/forms, included by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod drafts_and_autosave;
pub mod expressions;
pub mod field_authorization;
pub mod field_basics;
pub mod index;
pub mod translatable_fields;
pub mod validation;
