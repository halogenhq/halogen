---
title: Testing
description: Set up a test database, open a page as each role and check your whole panel with a few lines.
---

## Introduction

You may test a panel like any other part of your Laravel application. Send a request as a user, then check the response and the database. Halogen adds helpers for the parts of a panel, such as tables, forms and actions.

This test :rust[creates]:go[creates]:php[takes] two orders and opens the **Pending** tab as a staff member. The tab should list only one of them:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/index.rs#test-and-deploy/index/2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/index/tests/orders_test.go#test-and-deploy/index/2]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/PendingOrdersTest.php#test-and-deploy/index/2]{meta='title="tests/Feature/PendingOrdersTest.php"'}

Check which order is in the list, and not only how many there are. A test that only counts also passes when the list shows the wrong order.

## Setting up the tests

:::rust
Write a function that starts your application for a test. This one runs your migrations and your seeder in a database that no other test uses:
:::

:::go
Write a function that gives each test a client of your application. This one runs your migrations and your seeder in a database that no other test uses:
:::

:::php
Write a base class for your tests. This one runs your migrations and your seeder, and undoes what each test writes:
:::

::include[../../rust/examples/shop/src/testing.rs#test-and-deploy/set-up-tests/3]{meta='title="src/testing.rs"'}

::include[../../go/examples/shop/tests/tests.go#test-and-deploy/set-up-tests/3]{meta='title="tests/tests.go"'}

::include[../../php/examples/shop/docs/app/Testing/TestCase.php#test-and-deploy/set-up-tests/3]{meta='title="tests/TestCase.php"'}

:::rust
Name the test database with `DATABASE_URL` in `.env.testing`. On PostgreSQL and MySQL, each test gets its own copy of that database. The database user must be allowed to create databases.

Each `#[laravel::test]` calls `create` for you. Use `create_with` to test a resource in a panel other than your own.
:::

:::go
Shop's tests use SQLite in memory by default. If you set `DATABASE_URL` to PostgreSQL or MySQL, each test gets its own copy of that database. The database user must be allowed to create databases. All tests of a package must name the same seeder.
:::

::::php
Shop's tests use SQLite in memory. To use another database, set `DB_CONNECTION` and `DB_DATABASE` in `phpunit.xml`.

:::warning
`RefreshDatabase` starts with `migrate:fresh`, which deletes every table. Give your tests a database of their own.
:::

The samples in this section use [Pest](https://pestphp.com). Tell Pest which class your tests extend with `pest()->extend(TestCase::class)->in('Feature')` in `tests/Pest.php`.

The samples take their records from Shop's seeder. You may create yours with factories instead.
::::

### Adding the helpers

:::rust
The helpers are in `halogen::testing`. They check that each answer has the shape that the browser expects: the pages, their messages and errors, and the JSON of the HTTP API.

Two fakes need the `testing` feature of `halogen` in your development dependencies: the [passkey](actions-and-accounts.md#logging-in-with-a-passkey) and the [company login](plugins-and-apis.md#replacing-a-service) of an AI client. The passkey also needs `passkeys`, which is on by default.

Import two preludes in each test file. Laravel's prelude has the application and its requests. Halogen's prelude adds `halogen()`, `assert_halogen()` and `FormData`:
:::

:::go
The helpers are in the package `halogenhq.dev/halogen/halogentest`. They check that each answer has the shape that the browser expects: the pages, their messages and errors, and the JSON of the HTTP API. Read a list with `ReadList`, a form with `ReadFormPage` and any other page with `ReadPage`:
:::

:::php
Add the trait `Halogen\Testing\InteractsWithPanels` to your tests, which gives them `$this->panel()`. Call `resource` on the panel, then open a page and check it:
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/orders_test.go#test-and-deploy/set-up-tests/1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersPageTest.php#test-and-deploy/set-up-tests/1]{meta='title="tests/Feature/OrdersPageTest.php"'}

:::rust
The browser sometimes asks for one part of a page again. To test such a request, send Inertia's headers and read the answer with `assert_halogen_partial_reload`. Send the panel's `asset_version` in the `x-inertia-version` header, or the panel answers `409`.

Every helper is in the [reference of `halogen::testing`](https://docs.rs/halogen/latest/halogen/testing/).
:::

:::go
Check the status of a response before you read its page. If your application has a `resources/js/pages` directory, Laravel's own `AssertInertia` fails on a page of the panel, because it looks for the page's file there.

Every helper is in the [reference of `halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest).
:::

:::php
The `@var` line tells your editor and PHPStan the type of `$this`. Your tests run without it.

If a page isn't part of a resource, open it by its path in the panel, as in `$this->panel()->get('settings')`. You may also read any response of Laravel's with `HalogenPage::from`.
:::

### Sharing props of your own

Your application may share a prop of its own with every page of the panel, such as the open project, :rust[from a middleware with `laravel::inertia::share`]:go[from a middleware with `inertia.Share`]:php[with `Inertia::share`]. The helpers don't check such a prop, unless it has the name of one of Halogen's. A misspelled prop of Halogen's still fails.

### Running the tests

:::rust
Run all of your tests with `cargo test`. The commands of Halogen put the tests of the admin panel in `tests/admin/`, with a line for each file in its `main.rs`. Cargo builds the directory as one program with the name `admin`. To run a single file, name it after the program:

```sh
cargo test --test admin orders
```

The tests of another panel are in a directory of its own, such as `tests/wholesale/`. If you have a `tests/admin.rs` already, the directory is `tests/admin_panel/`, because Cargo needs a name of its own for each program.

Your tests may be files directly in `tests/` too. Cargo builds each of those as a program of its own, which holds your application, Halogen and Laravel again. Many of them take more time to build and more space on your disk, so put a test of the panel in `tests/admin/` and add its line to `main.rs`, as in `mod orders;`.

These programs are in `target/`, with everything else that Cargo builds and the debug information of your code. To empty the directory, run `cargo clean`. The next build then compiles every crate again. How much debug information you keep is a choice of the [profile](https://doc.rust-lang.org/cargo/reference/profiles.html#debug) in your `Cargo.toml`. Cargo's guide to [build performance](https://doc.rust-lang.org/cargo/guide/build-performance.html) compares the choices. An application from `laravel new` starts with the one that it recommends.
:::

:::go
Run your tests with `go test ./...`. To run a single test, name it with `-run`, as in `go test ./tests -run TestOrders`.
:::

:::php
Run your tests with `php artisan test`. To run a single file, name it with `--filter`, as in `php artisan test --filter=PendingOrdersTest`.
:::

## Testing as each role

Open the same page as two roles, and check what each of them gets. In Shop, everyone may read the customers, but only an admin may delete one:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/customers_test.go#test-and-deploy/set-up-tests/5]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerRolesTest.php#test-and-deploy/set-up-tests/5]{meta='title="tests/Feature/CustomerRolesTest.php"'}

Without :rust[`acting_as`]:go[`ActingAs`]:php[`actingAs`], the request comes from a guest. :php[If one test changes the user, empty the session in between, because the session belongs to the first user.]

### Testing another panel

:::rust
If your application has several panels, choose one with `panel`, as in `app.halogen().panel::<Warehouse>()`. If the panel has tenants, choose the store with `tenant`, as in `app.halogen().tenant(&store)`. The user must belong to that store.
:::

:::go
The address names the panel, as in `/warehouse/orders`. If the panel has tenants, the address also names the store, as in `/admin/north/orders`. The user must belong to that store.
:::

:::php
If your application has several panels, choose one by its ID, as in `$this->panel('warehouse')`. If the panel has tenants, you must also name the store, as in `$this->panel(tenant: $store)`. The user must belong to that store.
:::

## Checking the whole panel

### Starting the panel

:rust[Halogen checks your panel when your application starts.]:go[Halogen checks your panel when your application starts.]:php[One test can check everything that your panel declares.] It finds mistakes such as two resources with the same address, or a filter on a column that doesn't exist. The installer writes this test for you:

::include[../../rust/examples/shop/tests/admin/panel_boots.rs#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/admin/panel_boots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/panel_test.go#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/panel_test.go"'}

::include[../../php/examples/shop/tests/Samples/AdminPanelTest.php#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/Feature/AdminPanelTest.php"'}

If you have several panels, check each of them.

:::go
You may check a single resource with `AssertResourceBoots`. To read its fields and columns as a user sees them, call `ResourceSchema` with that user's context, as in `client.ActingAs(&staff).Context()`. Without a user, it returns every field.
:::

:::php
The test also compares your panel with your models, your policies and your migrated tables. If it fails, it lists every problem at once.
:::

### Trying every page of a resource [#smoke-tests]

You may try a whole resource with one helper:php[, `assertWorks`]. It sorts and filters the list, opens each tab, and opens the Create and Edit pages. Then it saves a record, deletes it and creates it again through the form:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/smoke_test.go#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerPagesTest.php#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/Feature/CustomerPagesTest.php"'}

Give the helper these users and this function:

- A user who may do everything with the resource.
- The users who may not. The helper checks that each of them is refused at least one thing.
- A function that creates a record. The helper calls it more than once, so a value that must be unique, such as an email address, has to differ each time.

The helper doesn't run your own actions, so test those yourself. If your resource [leaves out a page](../resources/index.md#leaving-out-pages), it skips that page. Without an Edit page, it doesn't create a record through the form either, because it reads the values from that page.:rust[ It opens the View page only when there is no Edit page.]:go[ It opens the View page only when there is no Edit page.]

:::rust
The helper opens the resource in the panel `Admin`. If that panel has tenants, it uses the default store of the user.
:::

If a save answers `422`, your function makes a record that your own form doesn't accept. Compare its values with the form's rules.

For a [nested resource](../resources/nested-resources.md), :rust[use `assert_nested_resource_smoke`, which also takes the key of the parent.]:go[use `AssertNestedResourceSmoke`, which also takes the key of the parent.]:php[call `under` with the parent first.] Your function must then create records of that parent.

### Comparing the panel with the database

Your panel may need a column or an index that your migrations don't create. The [health checks](../production/health-checks.md) find this. You may run them in a test:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/doctor_test.go#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor_test.go"'}

::include[../../php/examples/shop/tests/Samples/HealthTest.php#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/Feature/HealthTest.php"'}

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

Set `baseURL` to `http://127.0.0.1:8001` in Playwright's configuration, then run the tests in another terminal:

```sh
npx playwright test --trace retain-on-failure
```

You may start from Shop's [test of an order](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts). It ships an order from the list, finds it under **Shipped** and checks the accessibility of the page.

### Starting the server from Playwright

Playwright may also start the server for you. Copy Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts), then build the application and fill the database as above. Leave out the command that starts the server. :rust[In your copy, replace `./shop-e2e` with the path of your own binary, such as `target/debug/shop`.]:php[In your copy, replace the command with `php artisan serve --port=${port}`, and pass the database in `DB_CONNECTION` and `DB_URL`.]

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
