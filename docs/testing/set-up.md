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

Set up feature tests that send panel requests as each role in your application, each against a database of its own.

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

Halogen's helpers ship in `halogen::testing`, so they need no dependency of their own. Import its prelude beside the framework's testing prelude.

`app.halogen()` returns a `TestPanel` for the default `Admin` panel at the path it registered. Its resource helpers return the framework's `TestRequest`: authenticate it with `acting_as`, then await it. `assert_halogen()` reads the response's page, checks its props and gives you Halogen's assertions on it. The [prelude reference](reference.md#the-prelude) lists what the prelude imports; the renderer's contract check is imported on its own.

## Check every page against the contract

Halogen's contract describes everything that passes between the server and the panel's renderer. With the `contract-checks` feature, every answer that a test reads through Halogen's assertions is validated against it:

- the page that `assert_halogen()` reads, with its props, its validation errors and its flash;
- the JSON that the global search and the form state helpers read;
- the JSON of the panel's other endpoints that [`AssertsHalogenJson`](reference.md#json-answers) reads: a select's options and option form, an upload's token, and the `422` of a request that sends JSON.

`halogen:install` enables the feature in your dev-dependencies, beside Halogen in your dependencies:

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.2"

[dev-dependencies]
halogen = { version = "0.2", features = ["contract-checks"] }
```

An answer that differs from the contract fails its test with the test's name, what the answer is, the JSON pointer of each difference and the contract's rule that it breaks, such as ``at `/panel/brandName`: null is not of type "string"``. The feature adds the `jsonschema` crate to your tests alone, and the application's build stays as it is.

`assert_halogen()` reads the response to a full visit, which carries every prop the page has, the shared ones included. A partial reload carries only the props it asks for, so read the response to a request that you send with the `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data` headers with `assert_halogen_partial_reload()`, which checks each prop that the reload carries against the page's definition. A page's own `reload_only(..)` and a widget's `widget_data::<W>()` send their reloads themselves and check them over the page they reload.

## Give each test its own database

Configure `app::testing::create()` in `src/testing.rs`, which `#[laravel::test]` calls to build each test's application:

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

`refresh_database()` builds a database of its own from your migrations for each test. It reads the connection from `.env.testing` or `.env`, and the database user needs permission to create databases. Since no two tests share a database, they run in parallel without seeing each other's records.

A fixed `APP_URL` makes URL assertions repeatable, four bcrypt rounds keep logins fast, and the `sync` queue runs queued work during the request unless a fake takes it. The framework's [database testing setup](https://laravel.com/rust/docs/0.x/testing#refreshing-the-database) describes the connection.

Run your application's tests from its crate:

```shell
cargo test
```

## Make a user of each role

Give the user factory a state for each role. Shop's default user is an admin, and `staff()` makes a member of staff:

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

Make the records a test needs with [model factories](https://laravel.com/rust/docs/0.x/factories), and set the values that its assertions read. A request without `acting_as` is a guest's; [account tests](accounts.md#test-what-a-guest-reaches) cover what a guest reaches.

## Pass the second factor and the tenant

Give the request the context that your panel requires before you send it:

- For [multi-factor authentication](../users-and-access/mfa.md), add `with_multi_factor_challenge_passed(&user)` after `acting_as`. Authentication alone doesn't pass the challenge.
- For [tenancy](../panels/tenancy.md), use `app.halogen().tenant(&store)` and create the user's membership in that store. [Tenant isolation tests](tenancy.md) check the boundaries.
- For [another panel](../panels/multiple-panels.md), call `panel::<Warehouse>()` before its request helpers.

Put the authentication and session setup that several tests repeat in your test crate's support module.

## Start from the generated tests

The generators write tests under `tests/`, beside the application code they exercise:

| Command | Test file and purpose |
|---|---|
| `halogen:install` | `panel_boots.rs`: [check the panel's configuration](smoke-tests.md#check-that-the-panel-boots) |
| `make:halogen-resource --generate` | `<records>_resource.rs`: a [smoke test](smoke-tests.md) and a [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) |
| `make:halogen-action` | `<action>_action.rs`: run a record action, a bulk action with `--bulk`, or a page action with `--page` |
| `make:halogen-page` | `<page>_page.rs`: open the page and, with `--form`, submit its form |
| `make:halogen-plugin` | `<plugin>_plugin.rs`: [check the plugin's contract](extensions.md#check-a-plugin) |

The resource and action tests use the user and record factories, and their generators warn when a model they need has no factory. Custom pages and `make:halogen-component` write no tests: test their props through the page that supplies them, and their rendering in a [browser](browser-tests.md).

## Put each test where its feature lives

Group tests by what the application does. Keep the orders list, its fields and its shipping actions together in `tests/orders.rs`. Test the roles, filters and writes that your configuration chooses; Halogen's own suite covers the pagination, submission and serialization that every panel shares.

## See also

- Guide: [Smoke-test every resource](smoke-tests.md)
- Guide: [Test resource pages and writes](resources.md)
- Reference: [`halogen::testing`](reference.md)
- Laravel for Rust: [Testing](https://laravel.com/rust/docs/0.x/testing)
