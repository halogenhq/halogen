//! The samples of docs/rust/forms' index, form state, guides and reference pages, which
//! the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod dependent_options;
pub mod drafts_and_autosave;
pub mod expressions;
pub mod extra_inputs;
pub mod field_authorization;
pub mod field_basics;
pub mod form_actions;
pub mod form_state;
pub mod index;
pub mod live_fields;
pub mod transforming_values;
pub mod translatable_fields;
pub mod tree_selects;
pub mod validation;
pub mod validation_rules;
