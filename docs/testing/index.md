---
title: Getting Started
description: Set up a test database, open a page as each role and check your whole panel with a few lines.
type: how-to
related:
  - testing/resources
  - testing/actions-and-accounts
  - testing/plugins-and-apis
  - production/health-checks
---

## Introduction

You test a panel like the rest of your Laravel application: send a request as a user, then check the response and the database. Halogen adds helpers that know about resources, tables, forms and actions.

This test :rust[creates]:go[creates]:php[takes] two orders and opens the **Pending** tab as a staff member. Only one of them should be there:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/index.rs#test-and-deploy/index/2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/index/tests/orders_test.go#test-and-deploy/index/2]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/PendingOrdersTest.php#test-and-deploy/index/2]{meta='title="tests/Feature/PendingOrdersTest.php"'}

Check which order is there as well as how many. If you only count, the test also passes when the list shows the wrong one.

## Setting up the tests

:::rust
Your application needs a function that starts it for a test. This one runs your migrations and your seeder in a database that only the test uses:
:::

:::go
Your tests need a client of your application. This one runs your migrations and your seeder in a database that only the test uses:
:::

:::php
Your tests extend a base class. This one runs your migrations and your seeder, and undoes what each test writes:
:::

::include[../../rust/examples/shop/src/testing.rs#test-and-deploy/set-up-tests/3]{meta='title="src/testing.rs"'}

::include[../../go/examples/shop/tests/tests.go#test-and-deploy/set-up-tests/3]{meta='title="tests/tests.go"'}

::include[../../php/examples/shop/docs/app/Testing/TestCase.php#test-and-deploy/set-up-tests/3]{meta='title="tests/TestCase.php"'}

:::rust
Set `DATABASE_URL` in `.env.testing`. On PostgreSQL or MySQL, each test gets a copy of the database, so its user must be allowed to create databases.

Each `#[laravel::test]` calls `create` for you. The `create_with` function serves another panel, for a test of a resource your own panel doesn't have.
:::

:::go
By default, Shop's tests use SQLite in memory. If you set `DATABASE_URL` to PostgreSQL or MySQL, each test gets a copy of the database, so its user must be allowed to create databases. All tests of a package must name the same seeder.
:::

::::php
Shop's tests use SQLite in memory. To use another database, set `DB_CONNECTION` and `DB_DATABASE` in `phpunit.xml`.

:::warning
`RefreshDatabase` runs `migrate:fresh` first, which deletes every table. Give your tests a database of their own.
:::

The samples on these pages use [Pest](https://pestphp.com). In `tests/Pest.php`, `pest()->extend(TestCase::class)->in('Feature')` tells Pest which class your tests extend.

The samples read their records from Shop's seeder. You may also create them with your own factories.
::::

### Adding the helpers

:::rust
Turn on the `contract-checks` feature in your development dependencies:

```toml
[dev-dependencies]
halogen = { version = "0.6", features = ["contract-checks"] }
```

Halogen then checks everything it reads against the shape the browser expects. This covers the pages, their messages and errors, and the JSON of the HTTP API. Without the feature, your tests still run but skip these checks.

Two fakes also need the `testing` feature: the [passkey](actions-and-accounts.md#logging-in-with-a-passkey) and the [company login](plugins-and-apis.md#replacing-a-service) of an AI client. The passkey needs `passkeys` as well, which is on by default.

Each test file imports two preludes. Laravel's brings the application and its requests, and Halogen's adds `halogen()`, `assert_halogen()` and `FormData`:
:::

:::go
The helpers are in the package `halogenhq.dev/halogen/halogentest`. They check everything they read against the shape the browser expects: the pages, their messages and errors, and the JSON of the HTTP API. Use `ReadList` for a list, `ReadFormPage` for a form and `ReadPage` for any other page:
:::

:::php
The helpers check everything they read against the shape the browser expects, and need a package for it:

```sh
composer require opis/json-schema --dev
```

The trait `Halogen\Testing\InteractsWithPanels` adds `$this->panel()` to your tests. Call `resource` on it, then the page to open. The page has the assertions:
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/orders_test.go#test-and-deploy/set-up-tests/1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersPageTest.php#test-and-deploy/set-up-tests/1]{meta='title="tests/Feature/OrdersPageTest.php"'}

:::rust
The browser sometimes asks for one part of a page again. To test such a request, add Inertia's headers and read the answer with `assert_halogen_partial_reload`. The `x-inertia-version` header must hold the panel's `asset_version`, or the panel answers `409`.

Then run your tests with `cargo test`. You may look up each helper in the [reference of `halogen::testing`](https://docs.rs/halogen/latest/halogen/testing/).
:::

:::go
Check the status of a response before you read its page. Laravel's own `AssertInertia` doesn't work here, since it looks for the page's file in your application.

Then run your tests with `go test ./...`. You may look up each helper in the [reference of `halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest).
:::

:::php
The `@var` line tells your editor and PHPStan what `$this` is. The tests run without it.

For a page that isn't part of a resource, use `$this->panel()->get('settings')` with its path in the panel. You may also read any response of Laravel's with `HalogenPage::from`.

Then run your tests with `php artisan test`.
:::

## Testing as each role

Most mistakes in a panel are about who may do what. Test a page as two roles and compare what they get. In Shop, everyone may read the customers, but only an admin may delete one:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/customers_test.go#test-and-deploy/set-up-tests/5]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerRolesTest.php#test-and-deploy/set-up-tests/5]{meta='title="tests/Feature/CustomerRolesTest.php"'}

If you leave out :rust[`acting_as`]:go[`ActingAs`]:php[`actingAs`], the request comes from a guest. :php[When one test changes the user, empty the session first, because it belongs to the user before.]

### Testing another panel

:::rust
If your application has several panels, name one with `panel`, as in `app.halogen().panel::<Warehouse>()`. In a panel with tenants, choose the store with `tenant`, as in `app.halogen().tenant(&store)`. The user must belong to that store.
:::

:::go
You name a panel by its address, such as `/warehouse/orders`. In a panel with tenants, the address holds the store, such as `/admin/north/orders`. The user must belong to that store.
:::

:::php
If your application has several panels, name one by its ID, as in `$this->panel('warehouse')`. In a panel with tenants, also name the store, as in `$this->panel(tenant: $store)`. The user must belong to that store.
:::

## Checking the whole panel

### Starting the panel

:rust[Halogen checks your panel when your application starts.]:go[Halogen checks your panel when your application starts.]:php[Halogen can check your whole panel at once.] It refuses two resources with the same address, or a filter on a column that doesn't exist. The installer writes a test for this:

::include[../../rust/examples/shop/tests/panel_boots.rs#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/panel_test.go#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/panel_test.go"'}

::include[../../php/examples/shop/tests/Samples/AdminPanelTest.php#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/Feature/AdminPanelTest.php"'}

If you have several panels, check each one.

:::go
You may also check one resource with `AssertResourceBoots`. To read its fields and columns as a user sees them, pass that user's context to `ResourceSchema`, as in `client.ActingAs(&staff).Context()`. Without a user, it returns every field.
:::

:::php
The test also compares your panel with your policies and your migrated tables. When it fails, it lists every problem.
:::

### Trying every page of a resource [#smoke-tests]

One helper:php[, `assertWorks`,] uses a whole resource for you. It sorts and filters the list, opens each tab and opens the Create and Edit pages. It then saves the record that your function made, deletes it, and creates it again through the form:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/smoke_test.go#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerPagesTest.php#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/Feature/CustomerPagesTest.php"'}

You give it a user who may do everything, :rust[and a function that creates a record]:go[and a function that creates a record]:php[and a function that creates a record. The helper calls it more than once, so give each record its own email address]. The other users must each be refused at least one thing, and the helper checks that they are. It doesn't run your own actions, so test those yourself.:rust[ It also only opens the View page of a resource without an edit page.]:go[ It also only opens the View page of a resource without an edit page.]

If your resource [leaves out a page](../resources/index.md#leaving-out-pages), the helper skips it. Without an edit page, it creates no record, since the values come from that page's form.

If a save answers `422`, your factory makes a record that your own form wouldn't accept. Compare its values with the form's rules.

For a [nested resource](../resources/nested-resources.md), :rust[use `assert_nested_resource_smoke`. It also takes the key of the parent, and]:go[use `AssertNestedResourceSmoke`. It also takes the key of the parent, and]:php[call `under` with the parent first, and] your function must create records of that parent.

### Comparing the panel with the database

Your panel may ask for a column or an index that your migrations don't create. The [health checks](../production/health-checks.md) find this, and a test may run them:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/doctor_test.go#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor_test.go"'}

::include[../../php/examples/shop/tests/Samples/HealthTest.php#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/Feature/HealthTest.php"'}

## Testing in a browser

The tests above never open a browser. For the keyboard, the layout or a component of your own, you may use [Playwright](https://playwright.dev). Install it with a package that checks accessibility:

```sh
npm install --save-dev @playwright/test @axe-core/playwright
npx playwright install chromium
```

Then create a database that only these tests use, and put its address in `E2E_DATABASE_URL`.

:::warning
The next command, `migrate:fresh`, deletes every table of that database. Check its name before you run it.
:::

Build your application, fill the database and start the server:

:::rust
```sh
cargo build
export DATABASE_URL="${E2E_DATABASE_URL:?}"
target/debug/shop migrate:fresh --seed --force
target/debug/shop serve --port 8001
```
:::

:::go
```sh
go build -o shop-e2e .
export DATABASE_URL="${E2E_DATABASE_URL:?}"
./shop-e2e migrate:fresh --seed --force
./shop-e2e serve --port 8001
```
:::

:::php
```sh
npm run build
export DB_CONNECTION=pgsql DB_URL="${E2E_DATABASE_URL:?}"
php artisan migrate:fresh --seed --force
php artisan serve --port=8001
```
:::

Set `baseURL` to `http://127.0.0.1:8001` in Playwright's configuration, and run the tests in another terminal:

```sh
npx playwright test --trace retain-on-failure
```

You may start from Shop's [test of an order](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts). It ships an order from the list, finds it under **Shipped** and checks the page's accessibility.

### Starting the server from Playwright

Playwright can start the server itself, as Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts) does. Copy it, then build the application and fill the database as above, but don't start the server. :rust[In the copy, replace `./shop-e2e` with the path of your own binary, such as `target/debug/shop`.]:php[In the copy, replace the command with `php artisan serve --port=${port}` and pass the database in `DB_CONNECTION` and `DB_URL`.]

The configuration reads the port and the database from two variables:

```sh
E2E_PORT=8001 E2E_DATABASE_URL="${E2E_DATABASE_URL:?}" npx playwright test
```

### Writing reliable browser tests

A few things help these tests:

- Look for a message inside the region named **Notifications**, since the page also announces it to screen readers.
- Give each test run that works at the same time a database and a port of its own.
- Compare screenshots only with the same browser and fonts.
- Test the keyboard yourself, since the accessibility check doesn't.
- When a test fails, open its trace with `npx playwright show-trace` to see each request.

## What to test next

- [Resources](resources.md): lists, forms, permissions, exports, pages and widgets.
- [Actions and accounts](actions-and-accounts.md): actions, events, logins and tenants.
- [Plugins and APIs](plugins-and-apis.md): plugins, the MCP server, the HTTP API and the assistant.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Start a request | `app.halogen()` | `client.ActingAs` | `$this->panel()` | Begin a request to the panel. |
| Another panel | `panel` | The address | `panel('warehouse')` | Choose the panel. |
| Tenant | `tenant` | The address | `panel(tenant: $store)` | Choose the store. |
| Read a page | `assert_halogen` | `ReadPage`, `ReadList`, `ReadFormPage` | `get`, `resource`, `HalogenPage::from` | Check the page's shape and read it. |
| Part of a page | `assert_halogen_partial_reload`, `asset_version` | | | Read what the browser asks for again. |
| Panel | `assert_panel_boots` | `AssertPanelBoots` | `assertPanelBoots` | Check that the panel starts. |
| Resource | | `AssertResourceBoots`, `ResourceSchema` | | Check one resource, or read its schema. |
| Whole resource | `assert_resource_smoke` | `AssertResourceSmoke` | `assertWorks` | List, create, edit and delete a record. |
| Nested resource | `assert_nested_resource_smoke` | `AssertNestedResourceSmoke` | `under`, `assertWorks` | Do the same under a parent. |
