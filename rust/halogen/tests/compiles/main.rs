//! The forms that the builders' types accept, built as one crate; `tests/ui` holds the ones that they reject.

// The cases declare types that only the compiler reads.
#![allow(dead_code)]

#[path = "../ui/support/mod.rs"]
mod support;

mod builder;
mod inputs_and_groups;
mod matching_columns;
mod repeater;
mod responsive_layout;
