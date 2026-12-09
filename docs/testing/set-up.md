---
title: Set up tests
description: Configure an isolated database for each test, import the testing preludes and send requests as each role.
type: how-to
related:
  - testing/smoke-tests
  - testing/resources
  - testing/reference
  - testing/browser-tests
prerequisites:
  - testing
---

Write a feature test of your panel the way you test the rest of a Laravel for Rust application: a test under `tests/` that sends a request as some user and asserts on the response.

Before you start: your application has a panel, as [Install Halogen](../getting-started/installation.md) sets one up.

## Import the preludes

`halogen` ships its test helpers in `halogen::testing`, so `Cargo.toml` needs no extra entry. A test file imports Halogen's prelude next to the framework's:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_team_opens_the_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource::<OrderResource>();
    Ok(())
}
```

`app.halogen()` returns a `TestPanel` for the default `Admin` panel at its registered path, `/admin` in Shop. Its helpers take the resource as a type parameter and return the framework's `TestRequest`, which you authenticate with `acting_as` and send with `.await`. `assert_halogen()` reads the Inertia page out of the response and checks its props against the types the renderer is built from. The prelude imports the request and assertion traits, common input types and contract checks. The [reference](reference.md#the-prelude) lists its exports; `assert_renderer_conforms` is imported separately.

## Give each test its own database

`#[laravel::test]` builds a fresh application for each test from `app::testing::create()`, in `src/testing.rs`. Call `refresh_database()` there, and each test runs against a database of its own, built from your migrations, so tests run in parallel and never see each other's records:

```rust,standalone_crate {title="src/testing.rs"}
# use app::*;
# mod testing {
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_URL", "http://localhost"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
}
# }
# fn main() {}
```

`refresh_database()` reads `DATABASE_URL` from `.env.testing` or `.env`, and the database user needs the right to create databases. A fixed `APP_URL` keeps the URLs that tests compare the same on every machine, and four bcrypt rounds keep each login fast. With `QUEUE_CONNECTION` set to `sync`, queued actions, exports and imports run inside the request unless a test fakes the queue. The framework's [testing guide](https://laravel.com/rust/docs/0.x/testing.md#refreshing-the-database) covers the rest of the set-up.

Run the tests with Cargo:

```shell
cargo test
```

## Make a user of each role

A test sends each request as a user, and the panel answers as their role allows. Give the user model's factory one state per role, so a test reads as who does what. Shop's factory makes an admin, and `staff()` makes a member of the staff:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::RecordAbility;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_keep_the_customers_that_admins_delete(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let panel = app.halogen();

    panel
        .index::<CustomerResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([customer.id])
        .assert_record_forbidden(RecordAbility::Delete, customer.id);
    panel
        .index::<CustomerResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_record_allowed(RecordAbility::Delete, customer.id);
    Ok(())
}
```

Make the records a test reads with the model's factories, as [factories](https://laravel.com/rust/docs/0.x/factories.md) describes, and name only the values the test checks. A request without `acting_as` is a guest's, which the panel sends to its login page unless it lets guests in (see [Test account flows](accounts.md#test-what-a-guest-reaches)).

## Pass the second factor and the tenant

A panel that asks more of each request than a login needs the test to say so:

- **A second factor.** `acting_as` logs the user in without the panel's login, and so without its [multi-factor challenge](../users-and-access/mfa.md). For a user who turned a second factor on, add `with_multi_factor_challenge_passed(&user)` to the request, which seeds the session as the challenge leaves it.
- **Tenants.** In a panel with [tenants](../panels/tenancy.md), `app.halogen().tenant(&store)` sends the requests under one tenant, as `/admin/{tenant}/orders`, and the user must belong to it (see [Test tenant isolation](tenancy.md)).
- **Another panel.** `app.halogen().panel::<Warehouse>()` sends the requests to the panel whose ID type is `Warehouse`, at its own path (see [Run several panels](../panels/multiple-panels.md)).

Fold the steps your panel needs into a helper of your test crate, such as a `tests/support/mod.rs` with an `acting_as_staff(&user)`, so each test reads as what it checks.

## Start from the generated tests

The generators write the first tests of the code they write, in files under `tests/` that you extend as the code grows:

| Command | Writes |
|---|---|
| `halogen:install` | `tests/panel_boots.rs`, which runs the [boot check](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-resource --generate` | `tests/<records>_resource.rs`, such as `tests/orders_resource.rs`, with the resource's [smoke test](smoke-tests.md) and [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `tests/<action>_action.rs`, which runs the action on a record, on a selection with `--bulk`, or from a page's header with `--page` |
| `make:halogen-page` | `tests/<page>_page.rs`, which opens the page, and saves its form with `--form` |
| `make:halogen-plugin` | `tests/<plugin>_plugin.rs`, which checks that the plugin [conforms](extensions.md#check-a-plugin) |

The resource and action tests make their users with the user model's factory and their records with the resource model's, and the command warns when either model has no factory. `make:halogen-component` and custom pages write no test: a component's props reach the page that shows it, whose tests read them, while what the component draws needs a [browser test](browser-tests.md).

## Put each test where its feature lives

Group the tests by the part of your application they cover, as `tests/orders.rs` for the orders list and its actions, rather than by Halogen's helpers. A test of a field, a column or an action sits beside the tests of its resource, and reads as what a user of each role can do there.

Test what your configuration decides, such as who may ship an order, which orders a tab counts, or what a save writes. Leave out what Halogen proves itself: that a list paginates, that a form submits, that the schema serializes.

## See also

- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Test resource pages and writes](resources.md)
- Reference: [`halogen::testing`](reference.md)
- Laravel for Rust: [Testing](https://laravel.com/rust/docs/0.x/testing.md)
