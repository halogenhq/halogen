---
title: Testing and Shipping
description: Test the store as each role, check its database and put it on a server.
type: tutorial
related:
  - tutorial/actions-and-dashboard
  - testing/index
  - production/health-checks
  - production/deployment
---

## Introduction

In the [last chapter](actions-and-dashboard.md) you finished the features of Shop. Before Olivia and Sam use it, you make sure that it works and that it keeps working. Then you put it on a server.

## Testing the store [#tests]

You will test that the panel starts, that each resource works, that only the right orders ship and what each role sees.

:::go
Your application's tests are in the `tests` directory, and its `New` function starts the application with an empty database. In the samples, replace `shop/docs/getting-started/tutorial/admin` with the path of your own `admin` package. Start each file in `tests` with `package tests`.
:::

### Checking that the panel starts

The installer wrote this test for you. It fails if two parts of the panel don't fit together:

::include[../../rust/examples/shop/tests/panel_boots.rs#getting-started/tutorial-ship/tests-1]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/panel_test.go#getting-started/tutorial-ship/tests-1]{meta='title="admin/panel_test.go"'}

:::rust
```sh
cargo test --test panel_boots
```
:::

:::go
```sh
go test ./admin -run TestThePanelBoots
```
:::

### Walking through every resource

:rust[`assert_resource_smoke`]:go[`AssertResourceSmoke`] opens the list, Create and Edit pages of a resource, and creates, edits and deletes a record as an admin. For the staff, it checks only that they are refused wherever the policy says no:

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_ship.rs#getting-started/tutorial-ship/tests-2]{meta='title="tests/smoke.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/smoke_test.go#getting-started/tutorial-ship/tests-2]{meta='title="tests/smoke_test.go"'}

:::rust
```sh
cargo test --test smoke
```
:::

:::go
```sh
go test ./tests -run TestResourceSmoke
```
:::

Both roles may change the items of an order, so that line names no staff. The test doesn't open the View page or try what the staff are allowed to do. [Testing Resources](../testing/resources.md) shows how to test those.

### Testing the shipping rule

The rule about shipping is your own, so it gets a test of its own. This file ships a pending order, tries to ship a delivered one, and ships a selection that holds one of each. The address uses the order's number, and the test then finds the order by its ID:

::include[../../rust/examples/shop/tests/mark_as_shipped.rs#getting-started/tutorial-ship/tests-3]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/mark_as_shipped_test.go#getting-started/tutorial-ship/tests-3]{meta='title="tests/mark_as_shipped_test.go"'}

:::rust
```sh
cargo test --test mark_as_shipped
```
:::

:::go
```sh
go test ./tests -run TestShip
```
:::

### Keeping an eye on what each role sees

A snapshot is a file that holds the form, the table and the actions of a resource, as one role sees them. If a change shows a field to the wrong role, the file changes too, and you see it in review:

::include[../../rust/examples/shop/tests/schema_snapshots.rs#getting-started/tutorial-ship/tests-4]{meta='title="tests/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/schema_test.go#getting-started/tutorial-ship/tests-4]{meta='title="tests/schema_test.go"'}

:::rust
```sh
cargo test --test schema_snapshots
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/snapshots/` and fails, so that you look at them. Run it again and it passes. Commit both files, and then run all your tests with `cargo test`.
:::

:::go
```sh
go test ./tests -run TestOrderSchema
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/testdata/snapshots/` and fails, so that you look at them. Run it again and it passes. Commit both files, and then run all your tests with `go test ./...`.
:::

When you change the resource on purpose, the test fails once more and writes the new version for you to review. [Testing](../testing/index.md) explains the other checks you may write.

## Checking the database

The tests don't tell you whether the store will be fast. The [doctor](../production/health-checks.md) compares your panel with your real database and points at columns that need an index:

```sh
laravel halogen:doctor
```

Counting a customer's orders and sorting products by price both get slow without an index. Create a migration for the columns it names:

```sh
laravel make:migration index_the_lists_and_relations
```

Leave out any index that your database already has:

::include[../../rust/examples/shop/database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs#getting-started/tutorial-ship/3]{meta='title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-ship/3]{meta='title="database/migrations/index_the_lists_and_relations.go"'}

Run it and check again. With `--strict`, the command exits with status `1` if anything is left to fix, so you may use it in a script:

```sh
laravel migrate
laravel halogen:doctor --strict
```

## Putting the store on a server

### Building the application

:::rust
Build the starter's frontend and the binary. Build on the same kind of system as your server:

```sh
npm ci
npm run build
cargo build --release
```

Copy `target/release/shop` and the `public/` directory to the server. The panel's own files are inside the binary.
:::

:::go
Build the starter's frontend and the binary. If your server runs another system, set `GOOS` and `GOARCH`:

```sh
npm ci
npm run build
go build -o shop .
```

Copy `shop` and the `public/` directory to the server. The panel's own files are inside the binary.
:::

The product photos are uploaded to storage, not built. Keep that directory from one release to the next.

### Setting the environment

Generate a key for the server, once:

```sh
./shop key:generate --show
```

Set it as `APP_KEY`, and use the same key for every release. Anything encrypted with the old key can't be read with another one.

Then set `DATABASE_URL` and these values:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

The Laravel :rust[[deployment guide](https://laravel.com/rust/docs/0.x/deployment)]:go[[deployment guide](https://laravel.com/go/docs/0.x/deployment)] explains the address and port to listen on, and what to set behind a proxy.

### Starting the store

Create the tables and run the doctor on the server:

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Then start the application:

```sh
./shop
```

Shipping an order runs in the request itself. Work that you queue, such as an import, needs a second process with the same environment:

```sh
./shop queue:work
```

Let a process manager run both, so that they start again after a crash. Restart both each time you deploy.

:::warning
Never run the seeders or `migrate:fresh` on the server. Create a real account for each person, with a password of their own and the right role.
:::

### Signing in

Open `https://shop.example.com/admin` and sign in as an admin. Look at the dashboard, open an order and check its items. Then sign in as a member of the staff and open `/admin/products/create`. The answer should be `403`.

## Next steps

You have built a panel from an empty application and put it to work. From here:

- [Deployment](../production/deployment.md) covers backups, storage and monitoring.
- [Global Search](../resources/global-search.md) finds any record from anywhere in the panel.
- [Importing](../resources/importing.md) and [Exporting](../resources/exporting.md) move records in and out.
- [Multi-Factor Authentication](../users/multi-factor-authentication.md) protects the accounts of your team.
