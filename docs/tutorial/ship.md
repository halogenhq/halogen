---
title: Ship it
description: Check Shop against its database, add the indexes its lists need, build a release binary and configure production and queue workers.
type: tutorial
related:
  - production/doctor
  - production/deployment
  - production/checklist
  - production/workers
prerequisites:
  - tutorial/tests
---

This chapter takes Shop to production. `halogen:doctor` reads the database and finds what no compiler or test sees: lists that sort and look up records by columns without an index. A migration adds them, and the doctor finds nothing. Then a release build turns the app into one binary. You configure its production environment, run its migrations and prepare workers for queued features.

## Before you start

You finished [Test the shop](tests.md): `cargo test` passes. Keep the development database seeded in [Add categories, customers and orders](relations.md). The doctor reads that database, rather than the isolated databases used by the tests.

## The doctor checks the shop against its database

The boot check and the tests read the code. The doctor reads the database too: for each resource, it compares the model's table with what the resource does with it, and prints which policy method decides each ability.

```shell
laravel halogen:doctor
```

```text
Panel
No problems found.

Resource `orders`
┌──────────┬───────────────────────┐
│ Ability  ┆ Policy method         │
╞══════════╪═══════════════════════╡
│ view_any ┆ OrderPolicy::view_any │
│ view     ┆ OrderPolicy::update   │
│ create   ┆ OrderPolicy::create   │
│ update   ┆ OrderPolicy::update   │
│ delete   ┆ OrderPolicy::delete   │
└──────────┴───────────────────────┘
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

On PostgreSQL, the report continues through the customers, products, categories and order items, and ends with "10 problems found." MySQL and MariaDB create indexes for foreign keys, so their reports have fewer findings. Each problem is one of two kinds:

- A relation's key with no index: `orders.customer_id`, `products.category_id`, `order_items.order_id` and `order_items.product_id`. On PostgreSQL a foreign key creates no index, yet the count of a customer's orders, the category filter and the items under an order all look records up by these columns.
- A sortable column with no index: `orders.total`, `customers.country`, `categories.name`, and the products' `price`, `stock` and `status`. Sorting by one of them reads the whole table before it returns ten rows.

The ability tables are worth a read as well. On every resource, the policy's `update` decides `view`, since none sets `view = true`: whoever may edit a record may open its View page.

## The indexes it asks for

Add them in one migration:

```shell
laravel make:migration index_the_lists_and_relations
```

```rust,standalone_crate {title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"}
use laravel::db::Transaction;

/// The indexes that `halogen:doctor` asks of the panel: the key of each relation, which
/// the counts, the filters and the items manager look records up by, and each column that
/// a list sorts by.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]);
            table.index(["total"]);
        })
        .await?;
    tx.schema()
        .alter("order_items", |table| {
            table.index(["order_id"]);
            table.index(["product_id"]);
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["category_id"]);
            table.index(["price"]);
            table.index(["stock"]);
            table.index(["status"]);
        })
        .await?;
    tx.schema()
        .alter("customers", |table| {
            table.index(["country"]);
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["name"]);
        })
        .await
}
# fn main() {}
```

Run it, then the doctor again:

```shell
laravel migrate
laravel halogen:doctor
```

Every resource reports "No problems found.", and so does the report's last line. The doctor exits successfully when its inspection completes, even when the report lists problems. An inspection error still fails the command. With `--strict` it exits with `1` when it finds a problem, so a deploy script can stop there:

```shell
laravel halogen:doctor --strict
```

[Check a release with `halogen:doctor`](../production/doctor.md) lists every check the doctor runs.

## A release build is one binary

```shell
cargo build --release
```

Cargo writes the binary to `target/release/`, named after the package, such as `target/release/shop`. It holds the whole panel: the React renderer's crate embeds the bundle that draws the pages, with its styles, fonts and icons, and the panel serves it from the binary. The embedded panel needs no asset build or asset-publishing command. Deploy the binary with the files your application serves from disk.

Your app's own frontend, the welcome page that `laravel new` created, still builds with `npm run build`, as the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment.md) describes. Put `public/`, `resources/views/` and `storage/` beside the binary on the server.

## The server has its environment

The production environment sets these, in a `.env` on the server or in the server's environment:

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```

- `APP_ENV=production` and `APP_DEBUG=false`: with debug on, a failed write's toast shows the error's message and the place in the code it came from.
- `APP_KEY`: a key of its own, from `./shop key:generate --show`. It encrypts the panel's cookies and upload tokens and signs the URLs of private files, so changing it later logs every user out.
- `APP_URL`: the address the team opens, over HTTPS, which the panel's emails and links use.
- `QUEUE_CONNECTION=database`: queued work goes into database tables for a worker. Shop queues no work, but exports, imports, queued actions and notifications can. Before enabling them, add the framework's queue tables, as [Queues](https://laravel.com/rust/docs/0.x/queues.md#the-jobs-table) shows. A starter application includes them in `create_jobs_table`; the finished Shop example does not.

Run the doctor on the server once the environment is set, and it reads the production database with the production settings. With `QUEUE_CONNECTION=sync`, it says "The default queue `sync` is `sync`, so queued exports, imports and notifications run inside the request."

## The release runs

Each deploy runs the migrations once, checks the release and restarts the server:

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

Run the server under your process manager, such as systemd, so it starts with the machine and restarts if it stops:

```shell
./shop
```

When you enable queued work and migrate the queue tables, run a worker under the process manager too:

```shell
./shop queue:work
```

Restart workers on every deploy so they run the release you deployed.

The server listens on `127.0.0.1:8000` unless `SERVER_HOST` and `SERVER_PORT` say otherwise. Behind a load balancer that ends HTTPS, trust it, as the framework's [middleware guide](https://laravel.com/rust/docs/0.x/middleware.md) shows, so the URLs that the panel builds start with `https://`. Point the load balancer's health check at `/up`.

Open `https://shop.example.com/admin` and log in. The seed's team logs in with the password `password`, so production gets the real team's accounts instead, through a seeder or a console command of your own.

:::warning
`migrate:fresh` drops every table. Never run it, or `--seed` with the demo data, against the production database.
:::

## What you built

- A clean report from `halogen:doctor`, after an index for every relation's key and sorted column.
- A release binary that serves the whole panel with no asset step.
- A production environment and a deploy that migrates and checks the release.
- The worker command and database prerequisites for features that queue work.

## What to read next

Shop is complete, and the code you wrote is the code of [`examples/shop`](https://github.com/halogenhq/halogen/tree/main/examples/shop). From here:

- [Core concepts](../core-concepts/index.md) explains why Halogen works the way the tutorial used it: the schema, type safety, authorization and the life of a write.
- [Resources](../resources/index.md), [Forms](../forms/index.md), [Tables](../tables/index.md) and [Actions](../actions/index.md) cover every builder the tutorial touched and the many it didn't.
- [Deploy a panel](../production/deployment.md) and the rest of Production cover files, realtime, several servers and observability.
- [Shop and The Forge](../getting-started/example-apps.md) shows where to find each feature in place, in a larger app.
