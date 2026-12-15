//! The HTTP cases of `conformance/http`, which every language's Forge answers the same, each a test of
//! its own on The Forge's seed in a database of its own, acting as the seeded staff member who first
//! took the persona's `Role`. Shop runs the cases of `smoke/`.

use std::path::Path;
use std::process::ExitCode;

use app::models::User;
use halogen::testing::HttpCases;

fn main() -> ExitCode {
    HttpCases::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"))
        .except("smoke")
        .acting_as_first(User::role)
        .run(|| {
            app::testing::configure()
                // Encrypts the seed's secrets the same in every run that reads a seeded copy of the database.
                .with_env("APP_KEY", "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE=")
                .seed_once(app::seeders::database)
        })
}
