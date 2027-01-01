//! The HTTP cases of `conformance/http`, which every language's Forge answers the same, each a test of
//! its own on The Forge's seed in a database of its own, acting as the seeded staff member who first
//! took the persona's `Role`. Shop runs the cases of `home/`, `releases/`, `smoke/` and
//! `samples/`, and `known-missing.json` lists those that wait for their phase.

use std::path::Path;
use std::process::ExitCode;

use app::models::User;
use halogen::testing::HttpCases;

fn main() -> ExitCode {
    HttpCases::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"))
        .except("home")
        .except("releases")
        .except("smoke")
        .except("samples")
        .known_missing(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/known-missing.json"))
        .acting_as_first(User::role)
        .run(app::testing::seeded)
}
