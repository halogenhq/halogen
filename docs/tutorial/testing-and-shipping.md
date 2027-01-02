---
title: Testing and Shipping
description: Test the store as each role, check its database and put it on a server.
---

## Introduction

In the [last chapter](actions-and-dashboard.md) you finished the features of Shop. In this one you write its tests, check its database and put it on a server.

## Testing the store [#tests]

You write four tests: the panel starts, each resource works, only open orders ship, and each role sees what it should.

:::rust
All four go in `tests/admin/`, which Cargo builds as [one test program](../testing/index.md#running-the-tests). When you add a file there, name it in `tests/admin/main.rs` too, as in `mod smoke;`. Cargo leaves out a file that `main.rs` doesn't name.
:::

:::go
Your application's tests are in the `tests` directory, and its `New` function starts the application with an empty database. In the samples, replace `shop/docs/getting-started/tutorial/admin` with the path of your own `admin` package. Start each file in `tests` with `package tests`.
:::

:::php
A new application runs its tests on SQLite in memory, so they leave your PostgreSQL database alone.
:::

### Checking that the panel starts

The installer wrote this test for you. It fails if two parts of the panel don't fit together:

::include[../../rust/examples/shop/tests/admin/panel_boots.rs#getting-started/tutorial-ship/tests-1]{meta='title="tests/admin/panel_boots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/admin/panel_test.go#getting-started/tutorial-ship/tests-1]{meta='title="admin/panel_test.go"'}

::include[../../php/examples/shop/tests/Samples/AdminPanelTest.php#getting-started/tutorial-ship/tests-1]{meta='title="tests/Feature/AdminPanelTest.php"'}

:::rust
```sh
cargo test --test admin panel_boots
```
:::

:::go
```sh
go test ./admin -run TestThePanelBoots
```
:::

:::php
```sh
php artisan test --filter=AdminPanelTest
```
:::

### Walking through every resource

:rust[`assert_resource_smoke`]:go[`AssertResourceSmoke`]:php[`assertWorks`] opens the list, Create and Edit pages of a resource, and creates, edits and deletes a record as an admin. For the staff, it checks only that they are refused wherever the policy says no:rust[:]:go[:]:php[. Create the file with `php artisan make:test ResourcesTest --pest`:]

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_ship.rs#getting-started/tutorial-ship/tests-2]{meta='title="tests/admin/smoke.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/smoke_test.go#getting-started/tutorial-ship/tests-2]{meta='title="tests/smoke_test.go"'}

::include[../../php/examples/shop/tests/Samples/ResourcesTest.php#getting-started/tutorial-ship/tests-2]{meta='title="tests/Feature/ResourcesTest.php"'}

:::rust
```sh
cargo test --test admin smoke
```
:::

:::go
```sh
go test ./tests -run TestResourceSmoke
```
:::

:::php
```sh
php artisan test --filter=ResourcesTest
```

The `@var` lines tell your editor what `$this` is. The tests run without them.
:::

Both roles may change the items of an order, :rust[so that line names no staff.]:go[so that line names no staff.]:php[so that test names no staff.] :rust[The test doesn't open the View page or try what the staff are allowed to do.]:go[The test doesn't open the View page or try what the staff are allowed to do.]:php[The test doesn't try what the staff are allowed to do.] [Testing Resources](../testing/resources.md) shows how to test those.

### Testing the shipping rule

You wrote the rule about shipping yourself, so test it too. This file ships a pending order, tries to ship a delivered one, and ships a selection that holds one of each. :rust[The address uses the order's number, and the test then finds the order by its ID:]:go[The address uses the order's number, and the test then finds the order by its ID:]:php[Create it with `php artisan make:test MarkAsShippedTest --pest`:]

::include[../../rust/examples/shop/tests/mark_as_shipped.rs#getting-started/tutorial-ship/tests-3]{meta='title="tests/admin/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/mark_as_shipped_test.go#getting-started/tutorial-ship/tests-3]{meta='title="tests/mark_as_shipped_test.go"'}

::include[../../php/examples/shop/tests/Samples/MarkAsShippedTest.php#getting-started/tutorial-ship/tests-3]{meta='title="tests/Feature/MarkAsShippedTest.php"'}

:::rust
```sh
cargo test --test admin mark_as_shipped
```
:::

:::go
```sh
go test ./tests -run TestShip
```
:::

:::php
```sh
php artisan test --filter=MarkAsShippedTest
```
:::

### Keeping an eye on what each role sees

A snapshot is a file that holds the form, the table and the actions of a resource, as one role sees them. If a change shows a field to the wrong role, the file changes too, and you see it in review:rust[:]:go[:]:php[. Create one more test with `php artisan make:test OrderSnapshotTest --pest`:]

::include[../../rust/examples/shop/tests/schema_snapshots.rs#getting-started/tutorial-ship/tests-4]{meta='title="tests/admin/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-ship/tests/schema_test.go#getting-started/tutorial-ship/tests-4]{meta='title="tests/schema_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrderSnapshotTest.php#getting-started/tutorial-ship/tests-4]{meta='title="tests/Feature/OrderSnapshotTest.php"'}

:::rust
```sh
cargo test --test admin schema_snapshots
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/snapshots/`. Read them and commit them, and leave them out of your formatter. Then run all your tests with `cargo test`.
:::

:::go
```sh
go test ./tests -run TestOrderSchema
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/testdata/snapshots/`. Read them and commit them, and leave them out of your formatter. Then run all your tests with `go test ./...`.
:::

:::php
```sh
php artisan test --filter=OrderSnapshotTest
```

The user decides what the snapshot holds, and the name that you pass only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/snapshots/`. Read them and commit them, and leave them out of your formatter. Then run all your tests with `php artisan test`.
:::

When you change the resource on purpose, the test fails once and writes the new version for you to review. [Testing](../testing/index.md) explains the other checks you may write.

## Checking the database

The tests don't tell you whether the store will be fast. The [doctor](../production/health-checks.md) compares your panel with your real database, and names the tables, columns and unique indexes that are missing:

:::rust
```sh
laravel halogen:doctor
```
:::

:::go
```sh
laravel halogen:doctor
```
:::

:::php
```sh
php artisan halogen:doctor
```
:::

Counting a customer's orders gets slow without an index once the store has many, and so does sorting products by price. The doctor names both kinds when a table reaches 100,000 rows. You already know that the store will grow, so create a migration for them:

:::rust
```sh
laravel make:migration index_the_lists_and_relations
```
:::

:::go
```sh
laravel make:migration index_the_lists_and_relations
```
:::

:::php
```sh
php artisan make:migration index_the_lists_and_relations
```
:::

Leave out any index that your database already has:

::include[../../rust/examples/shop/database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs#getting-started/tutorial-ship/3]{meta='title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-ship/3]{meta='title="database/migrations/index_the_lists_and_relations.go"'}

::include[../../php/examples/shop/docs/database/tutorial/index_the_lists_and_relations.php#getting-started/tutorial-ship/3]{meta='title="database/migrations/index_the_lists_and_relations.php"'}

Run it and check again. With `--strict`, the command exits with status `1` if anything is left to fix, so you may use it in a script:

:::rust
```sh
laravel migrate
laravel halogen:doctor --strict
```
:::

:::go
```sh
laravel migrate
laravel halogen:doctor --strict
```
:::

:::php
```sh
php artisan migrate
php artisan halogen:doctor --strict
```
:::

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

:::php
Copy the application to the server without its `vendor` directory. Then install the packages there, without those that only the tests need:

```sh
composer install --no-dev --optimize-autoloader
php artisan vendor:publish --tag=halogen-assets --force
```

The second command copies the panel's scripts and styles to `public/vendor`, so that your web server sends them without starting PHP. Point the web server at the `public/` directory.
:::

The product photos are uploaded to storage, not built. Keep that directory from one release to the next:rust[.]:go[.]:php[, and run `php artisan storage:link` on the server.]

### Setting the environment

Generate a key for the server, once:

:::rust
```sh
./shop key:generate --show
```
:::

:::go
```sh
./shop key:generate --show
```
:::

:::php
```sh
php artisan key:generate --show
```
:::

Set it as `APP_KEY`, and use the same key for every release. Anything encrypted with the old key can't be read with another one.

Then set :rust[`DATABASE_URL`]:go[`DATABASE_URL`]:php[the `DB_` variables] and these values:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

:rust[The Laravel [deployment guide](https://laravel.com/rust/docs/0.x/deployment) explains the address and port to listen on, and what to set behind a proxy.]:go[The Laravel [deployment guide](https://laravel.com/go/docs/0.x/deployment) explains the address and port to listen on, and what to set behind a proxy.]:php[Laravel's [deployment guide](https://laravel.com/docs/deployment) explains how to set up the web server.]

### Starting the store

:rust[Create the tables and run the doctor on the server:]:go[Create the tables and run the doctor on the server:]:php[Create the tables, cache the configuration and the panel, and run the doctor on the server:]

:::rust
```sh
./shop migrate --force
./shop halogen:doctor --strict
```
:::

:::go
```sh
./shop migrate --force
./shop halogen:doctor --strict
```
:::

:::php
```sh
php artisan migrate --force
php artisan optimize
php artisan halogen:doctor --strict
```
:::

:::rust
Then start the application:

```sh
./shop
```
:::

:::go
Then start the application:

```sh
./shop
```
:::

Shipping an order runs in the request itself. Work that you queue, such as an import, needs a :rust[second process with the same environment:]:go[second process with the same environment:]:php[worker beside the web server:]

:::rust
```sh
./shop queue:work
```
:::

:::go
```sh
./shop queue:work
```
:::

:::php
```sh
php artisan queue:work
```
:::

:rust[Let a process manager run both, so that they start again after a crash. Restart both each time you deploy.]:go[Let a process manager run both, so that they start again after a crash. Restart both each time you deploy.]:php[Let a process manager run it, so that it starts again after a crash. Run `php artisan queue:restart` each time you deploy.]

:::warning
Never run the seeders or `migrate:fresh` on the server. Create a real account for each person, with a password of their own and the right role.:php[ The `make:halogen-user` command does this, as in `php artisan make:halogen-user --set=role=admin --verified`.]
:::

### Signing in

Open `https://shop.example.com/admin` and sign in as an admin. Look at the dashboard, open an order and check its items. Then sign in as a member of the staff and open `/admin/products/create`. The answer should be `403`.

## Next steps

The store is running. These pages take you further:

- [Deployment](../production/deployment.md) covers backups, storage and monitoring.
- [Global Search](../resources/global-search.md) finds any record from anywhere in the panel.
- [Importing](../resources/importing.md) and [Exporting](../resources/exporting.md) move records in and out.
- [Multi-Factor Authentication](../users/multi-factor-authentication.md) protects the accounts of your team.
