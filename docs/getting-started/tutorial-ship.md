---
title: "Tutorial: test and ship"
description: Test the five resources and shipping rules, check indexes and deploy Shop with its renderer and queue worker.
type: tutorial
related:
  - getting-started/tutorial-actions
  - test-and-deploy/set-up-tests
  - test-and-deploy/doctor
  - test-and-deploy/deployment
---

Start with [the working dashboard](tutorial-actions.md#dashboard). Check the requests Sam can make before releasing Shop to the team.

![Shop’s sales dashboard with the two charts to check after deployment.](../../art/dashboard-light.webp)

## Test the shop [#tests]

:::rust
Keep the installer's boot test. Use the starter's test application and import the panel from `app`. Run the following commands from the application crate.
:::

:::go
Keep the installer's boot test in package `admin_test`. Replace `shop/docs/getting-started/tutorial/admin` with your module's `admin` package throughout these tests. Adjust the other `shop` imports to your module.
:::

::include[../../rust/examples/shop/tests/panel_boots.rs#getting-started/tutorial-ship/tests-1]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/panel_test.go#getting-started/tutorial-ship/tests-1]{meta='title="admin/panel_test.go"'}

:::rust
```sh
cargo test --test panel_boots
```

Resolve any missing registrations. The category picker, for example, needs the categories resource. Give `assert_resource_smoke` an admin, users who face denials and a factory for each resource.
:::

:::go
```sh
go test ./admin -run TestThePanelBoots
```

Resolve any missing registrations. Put the remaining files in package `tests` beside the starter's `New` function. Use factories so each test can run without the sales seed.
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_ship.rs#getting-started/tutorial-ship/tests-2]{meta='title="tests/smoke.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/smoke_test.go#getting-started/tutorial-ship/tests-2]{meta='title="tests/smoke_test.go"'}

:::rust
```sh
cargo test --test smoke
```

The helper follows the policies through pages, modals and writes. Include staff for catalog writes and customer and order deletes. Pass an empty list of denied users for items. Test shipping separately with the order number as the route key and the database ID for the read after each write.
:::

:::go
```sh
go test ./tests -run TestResourceSmoke
```

`AssertResourceSmoke` follows the policies through pages, modals and writes. Pass staff after the factory for the resources that deny them operations. Both roles can maintain items. Test shipping separately so a change to the policy can't change the expected outcome.
:::

::include[../../rust/examples/shop/tests/mark_as_shipped.rs#getting-started/tutorial-ship/tests-3]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/mark_as_shipped_test.go#getting-started/tutorial-ship/tests-3]{meta='title="tests/mark_as_shipped_test.go"'}

:::rust
```sh
cargo test --test mark_as_shipped
```

Check the toast and the saved shipment time, a forbidden response on a delivered order and one skip in a mixed selection. Pass the matching `Role` to `assert_schema_snapshot` to name each file.
:::

:::go
```sh
go test ./tests -run TestShip
```

Check the success toast and timestamp, a `403` on a delivered order and one skip in a mixed selection. Record the schema under each role with `AssertSchemaSnapshot`.
:::

::include[../../rust/examples/shop/tests/schema_snapshots.rs#getting-started/tutorial-ship/tests-4]{meta='title="tests/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/schema_test.go#getting-started/tutorial-ship/tests-4]{meta='title="tests/schema_test.go"'}

:::rust
```sh
cargo test --test schema_snapshots
```

A missing or changed snapshot writes the file and fails the assertion. Review `tests/snapshots/orders.admin.json` and `tests/snapshots/orders.staff.json`. Look for the form, table, infolist and actions. Commit the reviewed files after the tests pass.

```sh
cargo test --test schema_snapshots
cargo test
```
:::

:::go
```sh
go test ./tests -run TestOrderSchema
```

A missing or changed snapshot writes the file and fails the assertion. Review `orders.admin.json` and `orders.staff.json` in `tests/testdata/snapshots/`. Check the status tabs and both shipping patches. Commit the reviewed files after the tests pass.

```sh
go test ./tests -run TestOrderSchema
go test ./...
```
:::

## Deploy the shop

:::rust
Run the [doctor](../test-and-deploy/doctor.md) against the development database. Check the ability table. Viewing an order falls back to `OrderPolicy::update`. Read the findings for relationship keys, sort columns and environment settings.

```sh
laravel halogen:doctor
laravel make:migration index_the_lists_and_relations
```

Keep the generated filename. Compare the suggested indexes with the database and include only those missing.
:::

:::go
Run the [doctor](../test-and-deploy/doctor.md) against the development database. Check the ability table and the findings for relationship keys and sort columns. An index starting with status helps a tab. Counting a customer's orders needs an index starting with the customer key.

```sh
laravel halogen:doctor
laravel make:migration index_the_lists_and_relations
```

Keep the generated filename and registration. Import `context` and `go.laravel.com/schema`. Leave out indexes the database already supplies.
:::

::include[../../rust/examples/shop/database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs#getting-started/tutorial-ship/3]{meta='title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-ship/3]{meta='title="database/migrations/index_the_lists_and_relations.go"'}

:::rust
```sh
laravel migrate
laravel halogen:doctor
laravel halogen:doctor --strict
```

Strict mode exits with status `1` for outstanding problems. Resolve them before building for the target system.

```sh
cargo build --release
```

Deploy the binary from `target/release/` as `shop`. The renderer embeds the panel assets. If you serve the starter frontend, build it with `npm ci` and `npm run build`. Ship `public/` with the logos and favicon. Preserve uploaded photos in writable storage.

Generate the production key once with `./shop key:generate --show`. Keep it across releases so encrypted values remain readable. Set `APP_KEY` and the production `DATABASE_URL` in the deployment environment. Set the public URL and keep the jobs migration for the database queue.

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

Use forward migrations. Provision real team accounts with individual passwords and roles. Keep the development seed out of production.

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Follow [Laravel Rust deployment](https://laravel.com/rust/docs/0.x/deployment) to configure `SERVER_HOST`, `SERVER_PORT`, trusted hosts and proxies. Supervise the server and worker as separate processes with the same environment.

```sh
./shop
```

```sh
./shop queue:work
```
:::

:::go
```sh
laravel migrate
laravel halogen:doctor
laravel halogen:doctor --strict
```

Resolve outstanding problems if strict mode exits with status `1`. Build the starter frontend and the binary for the target system.

```sh
npm ci
npm run build
go build -o shop .
```

Deploy `shop` with `public/` and writable storage. Keep product photos across releases. The panel assets travel inside the binary.

Run `./shop key:generate --show` once and keep the key across releases. Supply `APP_KEY` and the production `DATABASE_URL` through the deployment environment. Set your public URL and keep the jobs migration for the database queue.

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

Create real team accounts with individual passwords and roles. Keep the development seed and `migrate:fresh` away from production.

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Set `SERVER_HOST`, `SERVER_PORT` and trusted proxies following [Laravel Go deployment](https://laravel.com/go/docs/0.x/deployment). Run the server under a process manager.

```sh
./shop
```

Shipping runs during the request. Supervise a separate worker for queued work.

```sh
./shop queue:work
```
:::

## The team can sign in

Restart the server and workers on each release. Check `/up` and open `/admin` over HTTPS. Verify both charts and an order's **Items** tab. Confirm staff can browse products and get `403` at `/admin/products/create`.

**Next** · Check [backups, storage and monitoring](../test-and-deploy/deployment.md) and compare your store with [the example apps](index.md#example-apps).
