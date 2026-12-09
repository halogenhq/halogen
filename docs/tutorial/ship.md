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

Prepare Shop for deployment by inspecting its database, adding the list and relation indexes, and building the release binary. Configure production settings, apply migrations and start the server. If you enable queued features, run a worker alongside it.

## Before you start

Finish [Test the shop](tests.md), ending with passing application tests; keep the development database seeded in [Add categories, customers and orders](relations.md) available for inspection.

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

Review the report for your engine and schema. PostgreSQL doesn't create indexes for foreign keys, while MySQL and MariaDB do. The index migration below covers the relation keys and sortable columns identified in Shop's lists; existing indexes can reduce the findings.

Check the ability tables too. Orders use `OrderPolicy::update` for View authorization. Products declare `view = true` and use `ProductPolicy::view`, so staff can read a product's View page without permission to edit it.

## The indexes it asks for

Generate the migration:

```shell
laravel make:migration index_the_lists_and_relations
```

Use this body, retaining the filename generated in your application:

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

Apply it and repeat the inspection:

```shell
laravel migrate
laravel halogen:doctor
```

Check that the report has no findings. The doctor's normal exit status indicates whether inspection completed, even if it found problems. Use strict mode to fail a deployment check when findings remain:

```shell
laravel halogen:doctor --strict
```

Strict mode returns `1` for findings; inspection errors fail the command too. [Check a release with `halogen:doctor`](../production/doctor.md) describes the checks and their remedies.

## The application builds as a release binary

The application matches [`examples/shop`](https://github.com/halogenhq/halogen/tree/main/examples/shop). Build on a system suitable for the deployment target:

```shell
cargo build --release
```

Check `target/release/` for the binary named by your application package, such as `shop`. The renderer crate embeds the panel's JavaScript, styles, fonts and icons, and the binary serves them.

Build the starter application's own frontend with `npm run build` if you deploy it. Put `public/`, `resources/views/` and `storage/` beside the binary following the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment.md). These files include the logos and any application pages or uploads served from disk.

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

Generate a production key with `./shop key:generate --show`. Keep it stable across deployments: it protects cookies, upload tokens and signed private-file URLs. `APP_URL` supplies the HTTPS address for generated links. `APP_DEBUG=false` keeps application error details out of write-failure toasts.

The database queue needs its tables before it can accept jobs. Shop's migrations don't include them; add the framework's queue migration before enabling queued exports, imports, actions or notifications, following [Queues](https://laravel.com/rust/docs/0.x/queues.md#the-jobs-table). The starter application supplies a `create_jobs_table` migration if you retained it.

Apply the release's migrations and run its check against production:

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

A successful strict check confirms the report has no findings under the production settings. A production `sync` queue produces a finding because queued work would run inside requests.

:::warning
Never use `migrate:fresh` against production or seed it with Shop's development accounts. Create the real team's accounts with your own seeder or command.
:::

## The server and workers run the release

Start the application under a process manager that restarts it after failure or reboot:

```shell
./shop
```

Set `SERVER_HOST` and `SERVER_PORT` for the address your deployment uses. Behind a proxy that terminates HTTPS, configure trusted proxies following the framework's [middleware guide](https://laravel.com/rust/docs/0.x/middleware.md). Send health checks to `/up`.

After enabling queued work and migrating its tables, run a worker under the process manager as well:

```shell
./shop queue:work
```

Restart workers with each deployment so they use that release's binary. Open `https://shop.example.com/admin` and log in with a real team account. Check the dashboard and an order's View page over HTTPS.

To extend the application, follow [Resources](../resources/index.md), [Forms](../forms/index.md), [Tables](../tables/index.md) and [Actions](../actions/index.md). [Core concepts](../core-concepts/index.md) explains their design, and [Shop and The Forge](../getting-started/example-apps.md) points to examples of the features.

## What you built

- Database indexes checked by `halogen:doctor --strict`.
- A release binary with embedded panel assets.
- A production environment and migration check.
- Server and worker commands for the process manager.

## Next

[Deploy a panel](../production/deployment.md)
