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

Set up isolated feature tests that send panel requests as each role in your application.

Before you start: [Install Halogen](../getting-started/installation.md) and register your panel.

## Import the preludes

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

Halogen's helpers ship in `halogen::testing`; they need no separate dependency. Import its prelude beside the framework's testing prelude.

`app.halogen()` returns a `TestPanel` for the default `Admin` panel at its registered path. Resource helpers return a framework `TestRequest`: add authentication with `acting_as`, then await it. `assert_halogen()` checks the page props and exposes Halogen's assertions. The [prelude reference](reference.md#the-prelude) lists the imports; the renderer contract check is imported separately.

## Check every page against the contract

Halogen's contract describes everything that passes between the server and the panel's renderer. With the `contract-checks` feature, every page that a test reads through `assert_halogen()` is validated against it: the page's props, its validation errors and its flash, and the JSON of the global search and the form state helpers. `halogen:install` enables the feature in your dev-dependencies, beside Halogen in your dependencies:

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.2"

[dev-dependencies]
halogen = { version = "0.2", features = ["contract-checks"] }
```

A page that differs from the contract fails its test with the test's name, the page's component, the JSON pointer of each difference and the contract's rule that it breaks, such as ``at `/panel/brandName`: null is not of type "string"``. The feature adds the `jsonschema` crate to your tests alone; the application's build is unchanged.

## Give each test its own database

Configure `app::testing::create()` in `src/testing.rs`, which `#[laravel::test]` uses to build each test's application:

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

`refresh_database()` builds a separate database from your migrations for each test. It reads the connection from `.env.testing` or `.env`; the database user needs permission to create databases. Separate databases let tests run in parallel without sharing records.

A fixed `APP_URL` makes URL assertions repeatable. Four bcrypt rounds reduce login time. The `sync` queue executes queued work during the request unless a fake intercepts it. See the framework's [database testing setup](https://laravel.com/rust/docs/0.x/testing#refreshing-the-database) for connection details.

Run your application's tests from its crate:

```shell
cargo test
```

## Make a user of each role

Give the user factory a state for each role. Shop's default user is an admin; `staff()` creates staff:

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

Use [model factories](https://laravel.com/rust/docs/0.x/factories) for the records a test needs, setting the values relevant to its assertions. A request without `acting_as` is a guest request; [account tests](accounts.md#test-what-a-guest-reaches) cover its access.

## Pass the second factor and the tenant

Select the context required by your panel before sending a request:

- For [multi-factor authentication](../users-and-access/mfa.md), add `with_multi_factor_challenge_passed(&user)` after `acting_as`. Authentication alone does not pass the challenge.
- For [tenancy](../panels/tenancy.md), use `app.halogen().tenant(&store)` and create the user's membership in that store. [Tenant isolation tests](tenancy.md) check the boundaries.
- For [another panel](../panels/multiple-panels.md), call `panel::<Warehouse>()` before its request helpers.

Put repeated authentication and session setup in your test crate's support module.

## Start from the generated tests

The generators place tests under `tests/` beside the application code they exercise:

| Command | Test file and purpose |
|---|---|
| `halogen:install` | `panel_boots.rs`: [check panel configuration](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-resource --generate` | `<records>_resource.rs`: a [smoke test](smoke-tests.md) and a [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `<action>_action.rs`: run a record action, a bulk action with `--bulk`, or a page action with `--page` |
| `make:halogen-page` | `<page>_page.rs`: open the page and, with `--form`, submit its form |
| `make:halogen-plugin` | `<plugin>_plugin.rs`: [check the plugin contract](extensions.md#check-a-plugin) |

Resource and action tests use the user and record factories. Their generators warn if a required model has no factory. Custom pages and `make:halogen-component` generate no tests: test their props through the page that supplies them and their rendering in a [browser](browser-tests.md).

## Put each test where its feature lives

Group tests by application behavior. Keep the orders list, its fields and its shipping actions together in `tests/orders.rs`. Test the roles, filters and writes your configuration chooses; Halogen's own suite covers the shared pagination, submission and serialization machinery.

## See also

- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Test resource pages and writes](resources.md)
- Reference: [`halogen::testing`](reference.md)
- Laravel for Rust: [Testing](https://laravel.com/rust/docs/0.x/testing)
