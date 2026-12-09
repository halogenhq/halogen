//! The documentation pages whose code samples compile here, as doctests against the shop's models:
//! `halogen` builds without a database driver, so its own doctests can't declare a model.
//!
//! A page joins with a line in `pages!`, an item named after the page and the page's path from the
//! repository's root, as `Resources = "crates/halogen/docs/resources.md",`. Each of its Rust samples is
//! then a crate of its own:
//!
//! - a sample of the reader's code opens its fence with `rust,standalone_crate`, starts with a hidden
//!   `# use app::*;` so that `crate::models::Product` resolves, and, when it only declares items, ends
//!   with a hidden `# fn main() {}`;
//! - a sample that is a test opens its fence with `rust,no_run,test_harness` and imports from `app::`,
//!   as a file under `tests/` does.
//!
//! `cargo test -p halogen-shop --doc` compiles every page's samples, and `--doc Resources` one page's.

macro_rules! pages {
    ($($page:ident = $file:literal,)*) => {
        $(
            #[doc = include_str!(concat!("../../../", $file))]
            pub struct $page;
        )*
    };
}

pages! {}
