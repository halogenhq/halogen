//! Shop's smoke cases, `conformance/http/smoke`, which every language's Shop answers the same: each
//! resource walked through its list, pages and writes by an admin, who holds every ability, and
//! refused to the staff where its policy keeps them out. Each case is a test of its own on the
//! shop's seed in a database of its own, acting as the seeded member of the team who first took the
//! persona's `Role`.

use std::path::Path;
use std::process::ExitCode;

use app::models::User;
use halogen::testing::HttpCases;

fn main() -> ExitCode {
    HttpCases::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"),
    )
    .only("smoke")
    .acting_as_first(User::role)
    .run(|| app::testing::configure(app::configure()))
}
