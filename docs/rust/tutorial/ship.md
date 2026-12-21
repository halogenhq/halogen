---
title: Deploy the shop
description: Inspect database findings, build the release and configure production application, migration and worker processes.
type: tutorial
related:
  - test-and-deploy/doctor
  - test-and-deploy/deployment
  - test-and-deploy/workers
prerequisites:
  - tutorial/tests
---

Build Shop as a release binary and check the database it will serve. After deployment, verify the dashboard and an order with a real team account.

![Shop's dashboard with the overview and both sales charts.](../../../art/dashboard-light.webp)

## Before you start

Complete [Test the shop](tests.md). Start on the tutorial database so you can inspect the queries and indexes before releasing the application.

## The doctor identifies configuration work

Run [the doctor](../../test-and-deploy/doctor.md) against the migrated database.

```shell
laravel halogen:doctor
```

Check the ability table for each resource. For example, order viewing uses `OrderPolicy::update` because you didn't give it a separate view check.

Read the findings for relation keys, sort columns and environment settings. The same migration can produce different reports. MySQL may already have an index for a foreign key that needs an explicit index on PostgreSQL.

## The lists have supporting indexes

Generate a migration to fill the gaps in your report.

```shell
laravel make:migration index_the_lists_and_relations
```

Keep the generated filename. Compare the indexes below with the ones already present. Include only the missing ones.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs#tutorial/ship/3]{meta='title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"'}

The customer and item keys support counts and the items manager. The other indexes support sorting, including price and stock on the product list. Apply the changes and inspect the result.

```shell
laravel migrate
laravel halogen:doctor
```

Use strict mode for the release check.

```shell
laravel halogen:doctor --strict
```

An exit status of `1` means findings remain. Read the report before proceeding. Adding indexes won't resolve an environment finding.

## The release contains its renderer

Build for the system where Shop will run.

```shell
cargo build --release
```

Find the application binary under `target/release/`. The commands below call it `shop`. The renderer embeds the panel's scripts, styles, fonts and icons. You can serve them without a Node process.

Ship the logos and favicon from `public/` alongside the application. If you serve the starter frontend too, build its assets separately. Follow the [Laravel Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment) for application files and storage.

## Production has stable secrets and migrated storage

Replace the example values with your production settings. Generate the application key once with `./shop key:generate --show`. Store it securely and reuse it across releases so the application can read existing encrypted values.

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```

Use HTTPS and leave debugging off. The database queue needs the jobs migration. The shipping actions run in the request, but queued exports and imports need a worker. A synchronous production queue raises a doctor finding.

:::warning
Use forward migrations in production. `migrate:fresh` drops the tables. Provision the real team separately and keep the development seeder out of production.
:::

Run the migrations and check the deployed configuration against the production connection.

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

## The server and worker use the release

Set `SERVER_HOST` and `SERVER_PORT` for your deployment. Configure trusted hosts and proxies. Run the server under a process manager and point health checks at `/up`.

```shell
./shop
```

For queued work, supervise a second process with the same binary and environment.

```shell
./shop queue:work
```

Restart the workers on each release. Open `/admin` over HTTPS and check both charts and an order's **View** page. Verify that staff can browse the catalog and can't open the product creation page.

Review the [production checklist](../../test-and-deploy/deployment.md#checklist) for backups, storage and monitoring. [Shop and The Forge](../getting-started/example-apps.md) compares your store with the example applications.

## What you built

- An ability and database review for the tutorial panel.
- A migration for the indexes your engine needs.
- A release binary that serves its own panel assets.
- Production checks for the server and workers.

## Next

[Deploy a panel](../../test-and-deploy/deployment.md)
