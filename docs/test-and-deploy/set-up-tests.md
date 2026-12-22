---
title: Set up tests
description: Isolate a seeded database, exercise the panel as each role and run a browser test against a disposable copy.
type: how-to
related:
  - test-and-deploy/test-resources
  - test-and-deploy/test-actions
  - test-and-deploy/test-extensions
  - test-and-deploy/doctor
  - reference/commands
---

:::rust
Give each `#[laravel::test]` an isolated application. In `src/testing.rs`, call `refresh_database()` before `seed_once`. Set `DATABASE_URL` in `.env.testing`. On a database server, give the test user permission to create databases. Shop pins the URL for redirects and runs jobs synchronously.
:::

:::go
Build each client with `laraveltest.RefreshDatabase`. Use the same `SeedOnce` in every test of a package. Shop defaults to SQLite in memory. If `DATABASE_URL` selects PostgreSQL or MySQL, give the test user permission to create the numbered database copies.
:::

::include[../../rust/examples/shop/src/testing.rs#test-and-deploy/set-up-tests/3]{meta='title="src/testing.rs"'}

::include[../../go/examples/shop/tests/tests.go#test-and-deploy/set-up-tests/3]{meta='title="tests/tests.go"'}

## Check every page against the contract

:::rust
Enable `contract-checks` on your `halogen` development dependency. It checks page props, flash data, errors and JSON responses against the embedded contract. Use `assert_halogen_partial_reload()` for a partial response you request yourself.

Import both testing preludes. Laravel Rust supplies the application and HTTP assertions. Halogen adds `halogen()`, `assert_halogen()` and `FormData`. Enable `testing` for `FakeIdentityProvider` and add `passkeys` for `FakeAuthenticator`. Look up individual helpers in [`halogen::testing`](https://docs.rs/halogen/latest/halogen/testing/).
:::

:::go
Import [`halogentest`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest) in your `_test.go` files. Its readers check full pages, partial props, flash data, errors and JSON responses against the embedded contract. Use `NewFakeIdentityProvider` for enterprise authorization and `NewFakeAuthenticator` for passkeys. Check the HTTP status before reading the page. Laravel Go's `AssertInertia` looks for a local component file, which bundled pages lack.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/orders_test.go#test-and-deploy/set-up-tests/1]{meta='title="tests/orders_test.go"'}

## Compare two roles

:::rust
Run `cargo test` from the application crate. Shop's factory creates an admin by default. Call `staff()` to change the role. Omit `acting_as` for a guest. Use `panel::<Warehouse>()` for another panel and `tenant(&store)` after creating a membership. For a versioned Inertia visit, read `asset_version().await` from the test panel.
:::

:::go
Run `go test ./...` from the module root. Shop's factory creates an admin by default. Apply `factories.Staff` to change the role. Omit `ActingAs` for a guest. Use the panel's own path and include the store slug after creating a membership.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/tests/customers_test.go#test-and-deploy/set-up-tests/5]{meta='title="tests/customers_test.go"'}

## Smoke tests

:::rust
Start with the boot test that `halogen:install` writes in `tests/panel_boots.rs`. Check each panel separately. A boot failure groups problems with declarations.
:::

:::go
Start with `admin/panel_test.go` from `halogen:install`. Use `AssertPanelBoots` for each panel to catch conflicting slugs, invalid field bindings and other declaration errors.
:::

::include[../../rust/examples/shop/tests/panel_boots.rs#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/panel_test.go#test-and-deploy/set-up-tests/smoke-tests-3]{meta='title="tests/panel_test.go"'}

:::rust
Give `assert_resource_smoke` a user with full access, users denied at least one operation each and an async factory. It exercises sorts, filters, tabs and a write cycle. If Edit returns `422`, compare the factory with the form's rules. For a nested resource, use `assert_nested_resource_smoke` with the parent's route key and a factory that creates its children.
:::

:::go
Pass the panel ID, resource, permitted user and factory to `AssertResourceSmoke`. Each user after the factory must lack at least one ability. The helper exercises sorts, filters, tabs and writes. If Edit returns `422`, check the factory's values. For `AssertNestedResourceSmoke`, pass the parent's route key before the factory and create children of that parent.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/smoke_test.go#test-and-deploy/set-up-tests/smoke-tests-1]{meta='title="tests/smoke_test.go"'}

:::rust
After migrations, use `app.command` to compare the resource declarations with the database. [Strict mode](doctor.md) fails on a finding.
:::

:::go
After migrations, run the [doctor](doctor.md) with the test client's `Command`. Strict mode makes a database finding fail the test.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/set_up_tests.rs#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/set-up-tests/smoke-tests/tests/doctor_test.go#test-and-deploy/set-up-tests/smoke-tests-5]{meta='title="tests/doctor_test.go"'}

## Browser tests

:::warning
`migrate:fresh` drops every table on its connection. Verify the disposable database name before each run. Use a separate database and port per parallel job.
:::

:::rust
Install `@playwright/test` and `@axe-core/playwright` in your application's `e2e` workspace. Run `npx playwright install chromium` there. Build Shop with `cargo build` and give it a test `APP_KEY`. Set `E2E_DATABASE_URL` to a disposable database that both processes can reach. From a standalone application root, start the server in a separate terminal.

```sh
export DATABASE_URL="${E2E_DATABASE_URL:?}"
target/debug/halogen-shop migrate:fresh --seed --force
target/debug/halogen-shop serve --host 127.0.0.1 --port 8001
```

Use a free port from 8001 upward. Set Playwright's `baseURL` to `http://127.0.0.1:8001` for this port. In `e2e`, run `npx playwright test --workers=1 --trace retain-on-failure` against the seed. Find **Mark as shipped** inside a pending order's row. Check that the row disappears, then find the same number under **Shipped**. Check keyboard focus separately from the axe scan. Compare screenshots with the same fonts and browser version. Inspect failed requests in the retained trace.
:::

:::go
Install `@playwright/test` and `@axe-core/playwright` in your application. Run `npx playwright install chromium`. Copy Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts) and [shipping and accessibility tests](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts) into `e2e/`.

Set a test `APP_KEY`, a free `E2E_PORT` from 8001 upward and `E2E_DATABASE_URL` for a disposable database shared by both processes.

```sh
go build -o shop-e2e .
DATABASE_URL="${E2E_DATABASE_URL:?}" ./shop-e2e migrate:fresh --seed --force
npx playwright test --config e2e/playwright.config.ts
```

Playwright starts the server, waits for the login page and keeps a trace on failure. Scope toast assertions to **Notifications** because the live region also announces the message. Use `npx playwright show-trace` with the reported trace path. Compare screenshots in both themes with the same browser and fonts. Check keyboard focus separately from the axe scan.
:::
