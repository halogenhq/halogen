//! Shop's smoke cases, `conformance/http/smoke`, which every language's Shop passes: each resource
//! walked through its list, pages and writes by an admin, who holds every ability, and refused to the
//! staff where its policy keeps them out, the catalog's writes and every delete. Each case is a test
//! of its own, on the shop's seed in a database of its own, acting as the persona that the case
//! names, the seeded member of the team of that `Role`.

use std::path::PathBuf;

use app::models::{Role, User};
use halogen::testing::HttpCases;
use laravel::Application;
use laravel::testing::TestRequest;
use serde_json::Value;

fn cases() -> HttpCases {
    HttpCases::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"))
}

/// The shop, seeded once for each copy of the database, so that its records keep the keys that the
/// cases name.
fn seeded() -> Application {
    app::testing::configure().seed_once(app::seeders::database).create()
}

/// The seeded member of the team who first took `persona`, a `Role`, such as `staff`.
async fn member(persona: &str) -> User {
    let role: Role = serde_json::from_value(Value::String(persona.to_owned()))
        .unwrap_or_else(|_| panic!("the persona {persona} isn't a role of the shop's"));
    User::query()
        .filter(User::role.eq(role))
        .order_by(User::id)
        .first_or_fail()
        .await
        .unwrap_or_else(|error| panic!("the seed has no {persona}: {error}"))
}

async fn passes(app: &Application, name: &str) {
    cases()
        .case(name)
        .assert_passes(app, async |request: TestRequest, persona: &str| {
            request.acting_as(&member(persona).await)
        })
        .await;
}

/// A test for each smoke case, by its name under `conformance/http`, and a check that the list names
/// them all.
macro_rules! cases {
    ($($test:ident => $name:literal,)*) => {
        $(
            #[laravel::test(app = seeded)]
            async fn $test(app: Application) {
                passes(&app, $name).await;
            }
        )*

        #[test]
        fn every_smoke_case_runs() {
            let listed = [$($name),*];
            let cases = cases();
            let missing: Vec<&str> = cases
                .names()
                .filter(|name| name.starts_with("smoke/") && !listed.contains(name))
                .collect();
            assert!(missing.is_empty(), "add a test for each of these cases: {missing:?}");
        }
    };
}

cases! {
    admins_run_the_orders_that_staff_never_delete => "smoke/orders",
    admins_run_the_customers_that_staff_never_delete => "smoke/customers",
    admins_keep_the_products_that_staff_read => "smoke/products",
    the_team_keeps_the_orders_lines => "smoke/order-items",
    admins_keep_the_categories_that_staff_read => "smoke/categories",
    admins_keep_the_tags_that_staff_read => "smoke/tags",
}
