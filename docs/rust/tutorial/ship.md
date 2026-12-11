---
title: Deploy the shop
description: Inspect database findings, build the release and configure production application, migration and worker processes.
type: tutorial
related:
  - deployment/doctor
  - deployment/deployment
  - deployment/checklist
  - deployment/workers
prerequisites:
  - tutorial/tests
---

Prepare the tested store for deployment with a database inspection, a release binary and production configuration. The panel's assets travel with the renderer crate; application files and storage still need a deployment location.

![Shop's dashboard, which the team checks after production sign-in.](../../../art/dashboard-light.webp)

## Before you start

Finish [Test the shop](tests.md). Use the tutorial application's own database and declarations for the checks below. Companion features in the complete Shop source aren't a deployment prerequisite.

## The doctor identifies configuration work

Inspect the configured database:

```shell
laravel halogen:doctor
```


Read each resource's ability table and findings. `halogen:doctor` checks relations, sortable columns, indexes and environment choices. Its findings depend on the engine and existing migrations; MySQL can supply foreign-key indexes that PostgreSQL doesn't create automatically.

The default order View page uses `OrderPolicy::update`. That follows the resource you built, which doesn't declare separate View authorization. Confirm those ability mappings as well as query indexes.

## The lists have supporting indexes

Generate an altering migration and use this complete function:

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


Keep its generated filename and inspect existing indexes before adding duplicates on your engine. Apply the migration and rerun inspection:

```shell
laravel migrate
laravel halogen:doctor
```

```shell
laravel halogen:doctor --strict
```


Strict mode exits with status `1` while findings remain. Resolve the actual report rather than assuming this migration makes every application configuration pass. The [doctor guide](../deployment/doctor.md) explains each finding category.

## The release contains its renderer

Build for the deployment system:

```shell
cargo build --release
```


The output binary is under `target/release`, named after the application package, such as `shop`. The renderer crate embeds JavaScript, CSS, fonts and icons. Serving these panel assets needs no Node process.

If you also deploy the starter application's frontend, build that frontend separately. Place its required `public`, view and storage files according to the framework's [deployment guide](https://laravel.com/rust/docs/0.x/deployment). The panel logos copied during setup are application assets.

## Production has stable secrets and migrated storage

Configure the production environment with real credentials:

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```


Generate the production key once with `./shop key:generate --show` and store it securely. Keep it stable across releases because cookies and encrypted tokens depend on it. Use an HTTPS `APP_URL` and disabled debug output.

For the database queue, retain or add the framework's jobs migration before enabling queued work. The store workflow's synchronous shipping action doesn't itself require a queued action worker, but exports, imports and other queued features do.

Apply migrations and inspect the production configuration:

```shell
./shop migrate --force
./shop halogen:doctor --strict
```


The strict check runs against the production connection and settings. A production sync queue is a finding even when local development used it successfully.

:::warning
Never run `migrate:fresh` or the development team seeder in production. Provision the real team with application-controlled accounts and passwords.
:::

## The server and worker use the release

Run the application under a process manager:

```shell
./shop
```


Configure `SERVER_HOST`, `SERVER_PORT`, trusted proxies and trusted hosts for the deployment. Serve HTTPS and send health checks to the application's `/up` endpoint.

When queued features are enabled, run a worker under the process manager too:

```shell
./shop queue:work
```


Restart workers with each release so their code matches the server. Open `/admin` over HTTPS, sign in as a real team member and inspect the dashboard and an order's View page. Check a denied staff operation as well as successful admin work.

Use the [production checklist](../deployment/checklist.md) for storage, backups and monitoring. [Shop and The Forge](../getting-started/example-apps.md) points to companion features to consider after the tutorial workflow is deployed.

## What you built

- Inspected database and deployment findings.
- A migration for list and relation indexes.
- A release binary with embedded panel assets.
- Production migration, server and worker procedures.

## Next

[Deploy a panel](../deployment/deployment.md)
