# Testing

Set up a test database, open a page as each role and check your whole panel with a few lines.

## Introduction

You may test a panel like any other part of your Laravel application. Send a request as a user, then check the response and the database. Halogen adds helpers for the parts of a panel, such as tables, forms and actions.

This test creates two orders and opens the **Pending** tab as a staff member. The tab should list only one of them:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_see_the_pending_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = create!(Order::factory() { number: "87001" }).await?;
    let shipped =
        create!(Order::factory() { number: "87002", status: OrderStatus::Shipped })
            .await?;

    app.halogen()
        .query([("tab", "pending")])
        .search("8700")
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_table_column_exists(Order::number)
        .assert_count_table_records(1)
        .assert_can_see_table_records([&pending.number])
        .assert_can_not_see_table_records([&shipped.number]);
    Ok(())
}
```

Check which order is in the list, and not only how many there are. A test that only counts also passes when the list shows the wrong order.

## Setting up the tests

Write a function that starts your application for a test. This one runs your migrations and your seeder in a database that no other test uses:

```rs title="src/testing.rs"
use halogen::Panel;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::models::User;

/// Create a fresh application for tests on the shop's seed, reading `.env.testing` or
/// `.env` with the overrides below.
pub fn create() -> Application {
    configure(crate::configure()).create()
}

/// Create one that serves `panel` in place of the shop's, for a test of a resource that
/// the shop's own panel doesn't register.
pub fn create_with(panel: Panel<User>) -> Application {
    configure(crate::configure_with(panel)).create()
}

pub fn configure(app: ApplicationBuilder) -> ApplicationBuilder {
    app.for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_NAME", "Halogen Shop"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            // The URLs that tests compare, whatever the developer's `.env` serves the
            // shop on.
            ("APP_URL", "http://localhost"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
        .seed_once(crate::seeders::database)
}
```

Name the test database with `DATABASE_URL` in `.env.testing`. On PostgreSQL and MySQL, each test gets its own copy of that database. The database user must be allowed to create databases.

Each `#[laravel::test]` calls `create` for you. Use `create_with` to test a resource in a panel other than your own.

### Adding the helpers

The helpers are in `halogen::testing`. They check that each answer has the shape that the browser expects: the pages, their messages and errors, and the JSON of the HTTP API.

Two fakes need the `testing` feature of `halogen` in your development dependencies: the [passkey](actions-and-accounts.md#logging-in-with-a-passkey) and the [company login](plugins-and-apis.md#replacing-a-service) of an AI client. The passkey also needs `passkeys`, which is on by default.

Import two preludes in each test file. Laravel's prelude has the application and its requests. Halogen's prelude adds `halogen()`, `assert_halogen()` and `FormData`:

```rs title="tests/orders.rs"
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

The browser sometimes asks for one part of a page again. To test such a request, send Inertia's headers and read the answer with `assert_halogen_partial_reload`. Send the panel's `asset_version` in the `x-inertia-version` header, or the panel answers `409`.

Every helper is in the [reference of `halogen::testing`](https://docs.rs/halogen/latest/halogen/testing/).

### Running the tests

Run all of your tests with `cargo test`. The commands of Halogen put the tests of the admin panel in `tests/admin/`, with a line for each file in its `main.rs`. Cargo builds the directory as one program with the name `admin`. To run a single file, name it after the program:

```sh
cargo test --test admin orders
```

The tests of another panel are in a directory of its own, such as `tests/wholesale/`. If you have a `tests/admin.rs` already, the directory is `tests/admin_panel/`, because Cargo needs a name of its own for each program.

Your tests may be files directly in `tests/` too. Cargo builds each of those as a program of its own, which holds your application, Halogen and Laravel again. Many of them take more time to build and more space on your disk, so put a test of the panel in `tests/admin/` and add its line to `main.rs`, as in `mod orders;`.

These programs are in `target/`, with everything else that Cargo builds and the debug information of your code. To empty the directory, run `cargo clean`. The next build then compiles every crate again. How much debug information you keep is a choice of the [profile](https://doc.rust-lang.org/cargo/reference/profiles.html#debug) in your `Cargo.toml`. Cargo's guide to [build performance](https://doc.rust-lang.org/cargo/guide/build-performance.html) compares the choices. An application from `laravel new` starts with the one that it recommends.

## Testing as each role

Open the same page as two roles, and check what each of them gets. In Shop, everyone may read the customers, but only an admin may delete one:

```rs title="tests/customers.rs"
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
    // The seed's customers come first, so the search finds this one.
    let panel = app.halogen().search(&customer.name);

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

Without `acting_as`, the request comes from a guest.

### Testing another panel

If your application has several panels, choose one with `panel`, as in `app.halogen().panel::<Warehouse>()`. If the panel has tenants, choose the store with `tenant`, as in `app.halogen().tenant(&store)`. The user must belong to that store.

## Checking the whole panel

### Starting the panel

Halogen checks your panel when your application starts. It finds mistakes such as two resources with the same address, or a filter on a column that doesn't exist. The installer writes this test for you:

```rs title="tests/admin/panel_boots.rs"
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

If you have several panels, check each of them.

### Trying every page of a resource

You may try a whole resource with one helper. It sorts and filters the list, opens each tab, and opens the Create and Edit pages. Then it saves a record, deletes it and creates it again through the form:

```rs title="tests/smoke.rs"
use app::admin::resources::{OrderResource, ProductResource};
use app::models::{Order, Product, User};
use halogen::testing::assert_resource_smoke;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_run_the_orders_that_staff_never_delete(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let order = async || Order::factory().create().await;
    assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], order).await
}

#[laravel::test]
async fn admins_keep_the_products_that_staff_read(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let product = async || Product::factory().create().await;
    assert_resource_smoke::<ProductResource>(&app, &admin, [&staff], product).await
}
```

Give the helper these users and this function:

- A user who may do everything with the resource.
- The users who may not. The helper checks that each of them is refused at least one thing.
- A function that creates a record. The helper calls it more than once, so a value that must be unique, such as an email address, has to differ each time.

The helper doesn't run your own actions, so test those yourself. If your resource [leaves out a page](../resources/index.md#leaving-out-pages), it skips that page. Without an Edit page, it doesn't create a record through the form either, because it reads the values from that page. It opens the View page only when there is no Edit page.

The helper opens the resource in the panel `Admin`. If that panel has tenants, it uses the default store of the user.

If a save answers `422`, your function makes a record that your own form doesn't accept. Compare its values with the form's rules.

For a [nested resource](../resources/nested-resources.md), use `assert_nested_resource_smoke`, which also takes the key of the parent. Your function must then create records of that parent.

### Comparing the panel with the database

Your panel may need a column or an index that your migrations don't create. The [health checks](../production/health-checks.md) find this. You may run them in a test:

```rs title="tests/doctor.rs"
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_doctor_finds_nothing(app: Application) {
    app.command("halogen:doctor --strict")
        .await
        .assert_successful();
}
```

## Testing in a browser

The tests above don't open a browser. To test the keyboard, the layout or a component of your own, you may use [Playwright](https://playwright.dev). Install it with a package that checks accessibility:

```sh
npm install --save-dev @playwright/test @axe-core/playwright
npx playwright install chromium
```

Create a database that only these tests use, and put its address in `E2E_DATABASE_URL`.

:::warning
The `migrate:fresh` command below deletes every table of that database. Check its name before you run the command.
:::

Build your application, fill the database and start the server:

```sh
cargo build
export DATABASE_URL="${E2E_DATABASE_URL:?}"
target/debug/shop migrate:fresh --seed --force
target/debug/shop serve --port 8001
```

Set `baseURL` to `http://127.0.0.1:8001` in Playwright's configuration, then run the tests in another terminal:

```sh
npx playwright test --trace retain-on-failure
```

You may start from Shop's [test of an order](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts). It ships an order from the list, finds it under **Shipped** and checks the accessibility of the page.

### Starting the server from Playwright

Playwright may also start the server for you. Copy Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts), then build the application and fill the database as above. Leave out the command that starts the server. In your copy, replace `./shop-e2e` with the path of your own binary, such as `target/debug/shop`.

Pass the port and the database in two variables:

```sh
E2E_PORT=8001 E2E_DATABASE_URL="${E2E_DATABASE_URL:?}" npx playwright test
```

### Writing reliable browser tests

Follow these rules to get the same result on each run:

- Look for a message inside the region named **Notifications**. The page also announces it to screen readers, so its text is there twice.
- If several runs work at the same time, give each its own database and port.
- Compare screenshots only from the same browser with the same fonts.
- Write tests for the keyboard, because the accessibility check doesn't cover it.
- If a test fails, open its trace with `npx playwright show-trace` to see each request.

## What to test next

- [Resources](resources.md): lists, forms, permissions, exports, pages and widgets.
- [Actions and accounts](actions-and-accounts.md): actions, events, logins and tenants.
- [Plugins and APIs](plugins-and-apis.md): plugins, the MCP server, the HTTP API and the assistant.

## Available methods

| Option | Method | Does |
|---|---|---|
| Start a request | `app.halogen()` | Begin a request to the panel. |
| Another panel | `panel` | Choose the panel. |
| Tenant | `tenant` | Choose the store. |
| Read a page | `assert_halogen` | Check the page's shape and read it. |
| Part of a page | `assert_halogen_partial_reload`, `asset_version` | Read what the browser asks for again. |
| Panel | `assert_panel_boots` | Check that the panel starts. |

| Whole resource | `assert_resource_smoke` | List, create, edit and delete a record. |
| Nested resource | `assert_nested_resource_smoke` | Do the same under a parent. |
