---
title: Set up tests
description: Configure isolated databases, contract checks and authenticated requests for panel tests.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Build feature tests with one database per test and users whose roles match your policies. [Install Halogen](../getting-started/installation.md) before configuring the test application.

## Import the preludes

Import the framework and Halogen preludes together. `app.halogen()` selects the registered `Admin` panel; resource helpers return a framework request. Authenticate with `acting_as`, await it, then use `assert_halogen()` to inspect the page.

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

## Check every page against the contract

Enable `contract-checks` in development dependencies, using the same Halogen version as your application. The installer includes this setting. Full visits, flash, validation errors and endpoint JSON are checked against `contract/v1`; a failure identifies the test, JSON pointer and violated rule.

Use `assert_halogen_partial_reload()` when sending partial-reload headers yourself. It validates the supplied props without requiring omitted shared props. `reload_only` and `widget_data` perform their own reload checks. The validator stays out of release builds when enabled only for tests.

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.2"

[dev-dependencies]
halogen = { version = "0.2", features = ["contract-checks"] }
```

## Give each test its own database

`#[laravel::test]` creates the application through `app::testing::create()`. Configure `refresh_database()` so each test runs migrations in a separate database. The connection comes from `.env.testing` or `.env`; its user needs database-creation rights.

A fixed URL makes links repeatable. The memory stores isolate sessions and cache, four bcrypt rounds reduce login work, and the synchronous queue completes jobs during requests unless a fake intercepts them. Run `cargo test` from the application crate.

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

```shell
cargo test
```

## Make a user of each role

Create records through factories and specify the values your assertions depend on. Shop creates admins by default; `staff()` selects staff. Omit `acting_as` to send a guest request.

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

## Pass the second factor and the tenant

Authentication alone does not complete MFA. Add `with_multi_factor_challenge_passed(&user)` when testing a protected feature rather than the challenge. Select `tenant(&store)` after creating membership, or `panel::<Warehouse>()` for another panel. Keep repeated session setup in test support.

## Start from the generated tests

Use generated tests as a starting point, then add policy-denied roles and application-specific assertions. Factories are required by the generated resource and action tests; generators warn when they cannot find one. Custom pages and components need tests through their supplying pages and browser controls.

| Command | Test file and purpose |
|---|---|
| `halogen:install` | `panel_boots.rs`: [check the panel's configuration](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-resource --generate` | `<records>_resource.rs`: a [smoke test](smoke-tests.md) and a [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `<action>_action.rs`: run a record action, a bulk action with `--bulk`, or a page action with `--page` |
| `make:halogen-page` | `<page>_page.rs`: open the page and, with `--form`, submit its form |
| `make:halogen-plugin` | `<plugin>_plugin.rs`: [check the plugin's contract](extensions.md#check-a-plugin) |

## Put each test where its feature lives

Keep order lists, shipping actions and their policy decisions together in `tests/orders.rs`. Test your configuration and domain rules. The framework suites cover shared submission, pagination and serialization machinery.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
