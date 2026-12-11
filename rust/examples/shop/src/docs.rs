//! The pages of the Rust edition of Halogen's documentation, `docs/rust/` at the repository's root, whose code
//! samples compile here as doctests against the shop's models: `halogen` builds without a database driver, so
//! its own doctests can't declare a model. The shared pages, `docs/shared/`, hold no Rust.
//!
//! Each section of the edition has its module, `docs/<section>.rs`, so that writers of different sections
//! never edit the same file. A page joins its section's `pages!` with an item named after the page and the
//! page's path from the repository's root, as `TextInput = "docs/rust/forms/text-input.md",`. Each of its Rust samples is
//! then a crate of its own:
//!
//! - a sample of the reader's code opens its fence with `rust,standalone_crate`, starts with a hidden
//!   `# use app::*;` so that `crate::models::Product` resolves, and, when it only declares items, ends with a
//!   hidden `# fn main() {}`;
//! - a sample that is a test opens its fence with `rust,no_run,test_harness` and imports from `app::`, as a
//!   file under `tests/` does;
//! - a sample of an API that isn't built yet opens its fence with `rust,ignore`, and its page's front matter
//!   names the phases it waits on, as `roadmap: [P55]`.
//!
//! A fence names its file as `rust,standalone_crate {title="src/admin/resources/products.rs"}`: rustdoc reads
//! the braces as its attribute block and skips the `title`, which the site shows above the code.
//!
//! `cargo test -p halogen-shop --doc` compiles every page's samples, `--doc forms::` one section's and
//! `--doc forms::TextInput` one page's. `rust/halogen/tests/docs.rs` checks that every page is attached.

// rustdoc knows no `title` attribute; `rust/halogen/tests/docs.rs` checks the fences instead.
#![allow(rustdoc::invalid_codeblock_attributes)]

macro_rules! pages {
    ($($page:ident = $file:literal,)*) => {
        $(
            #[doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../", $file))]
            pub struct $page;
        )*
    };
}

mod actions;
mod concepts;
mod deployment;
mod extending;
mod forms;
mod getting_started;
mod infolists;
mod integrations;
mod layouts;
mod notifications;
mod pages;
mod panels;
mod plugins;
mod readmes;
mod realtime;
mod reference;
mod resources;
mod tables;
mod tenancy;
mod testing;
mod tutorial;
mod upgrade;
mod users_and_access;
mod widgets;
