---
title: Ship it
description: Inspect Shop's database indexes, build the release binary and configure the production server and queue worker.
type: tutorial
related:
  - production/doctor
  - production/deployment
  - production/checklist
  - production/workers
prerequisites:
  - tutorial/tests
---

Prepare Shop for deployment: inspect its database, add the list and relation indexes and build the release binary. Then configure the production settings, apply the migrations and start the server, with a queue worker beside it once you enable queued features.

## Before you start

Finish [Test the shop](tests.md), which ends with passing application tests. Keep the development database that [Add categories, customers and orders](relations.md) seeded, since the inspection reads it.

## The doctor reports database findings

Run the database inspection:

```shell
laravel halogen:doctor
```

The report lists each resource's policy methods and findings. For orders without the index migration, it includes:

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

Read the report for your engine and schema. PostgreSQL doesn't create indexes for foreign keys, while MySQL and MariaDB do. The index migration below covers the relation keys and sortable columns of Shop's lists, and indexes you already have remove findings from the report.

Check the ability tables too. Orders authorize their View page with `OrderPolicy::update`. Products declare `view = true` and use `ProductPolicy::view`, so staff can read a product's View page without the right to edit it.

## The indexes it asks for

Generate the migration:

```shell
laravel make:migration index_the_lists_and_relations
```

Use this body, keeping the file name generated in your application:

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

Apply it and run the inspection again:

```shell
laravel migrate
laravel halogen:doctor
```

The report has no findings. The doctor's normal exit status says whether the inspection completed, whatever it found. Strict mode fails a deployment check while findings remain:

```shell
laravel halogen:doctor --strict
```

Strict mode exits with `1` on findings, and inspection errors fail the command too. [Check a release with `halogen:doctor`](../production/doctor.md) describes the checks and their remedies.

## The application builds as a release binary

Your application matches Shop's [finished source](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop). Build it on a system that suits the deployment target:

```shell
cargo build --release
```

`target/release/` holds the binary named after your application's package, such as `shop`. The renderer crate embeds the panel's JavaScript, styles, fonts and icons, and the binary serves them.

If you deploy the starter application's own frontend, build it with `npm run build`. Put `public/`, `resources/views/` and `storage/` beside the binary following the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment). These directories hold the logos and any application pages or uploads served from disk.

## Production has its environment and database

Set the environment on the server, replacing the example credentials and key:

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```

Generate a production key with `./shop key:generate --show` and keep it stable across deployments: it protects cookies, upload tokens and signed private-file URLs. `APP_URL` gives generated links their HTTPS address. `APP_DEBUG=false` keeps application error details out of write-failure toasts.

The database queue needs its tables before it accepts jobs. Shop's migrations don't create them, so add the framework's queue migration before you enable queued exports, imports, actions or notifications, following [Queues](https://laravel.com/rust/docs/0.x/queues#the-jobs-table). The starter application ships a `create_jobs_table` migration, if you kept it.

Apply the release's migrations and run its check against production:

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

A passing strict check confirms that the report has no findings under the production settings. A production `sync` queue is a finding, because queued work would run inside requests.

:::warning
Never run `migrate:fresh` against production or seed it with Shop's development accounts. Create the real team's accounts with your own seeder or command.
:::

## The server and workers run the release

Start the application under a process manager that restarts it after a failure or a reboot:

```shell
./shop
```

Set `SERVER_HOST` and `SERVER_PORT` to the address your deployment uses. Behind a proxy that terminates HTTPS, configure trusted proxies following the framework's [middleware guide](https://laravel.com/rust/docs/0.x/middleware). Send health checks to `/up`.

Once queued work is enabled and its tables migrated, run a worker under the process manager as well:

```shell
./shop queue:work
```

Restart the workers with each deployment so they run that release's binary. Open `https://shop.example.com/admin`, log in with a real team account, and check the dashboard and an order's View page over HTTPS.

To extend the application, follow [Resources](../resources/index.md), [Forms](../forms/index.md), [Tables](../tables/index.md) and [Actions](../actions/index.md). [Core concepts](../core-concepts/index.md) explains their design, and [Shop and The Forge](../getting-started/example-apps.md) points to examples of every feature.

## What you built

- Database indexes that `halogen:doctor --strict` accepts.
- A release binary with the panel's assets embedded.
- A production environment and its migration check.
- Server and worker commands for the process manager.

## Next

[Deploy a panel](../production/deployment.md)
