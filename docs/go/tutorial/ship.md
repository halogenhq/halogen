---
title: Deploy the shop
description: Inspect list indexes, build the application and run migrations, the server and queue workers with production settings.
type: tutorial
related:
  - reference/databases
  - deployment/csp
  - reference/optional-features
prerequisites:
  - tutorial/tests
---

Prepare the tested store for production. Check the database first, then build a binary that serves the panel and carries its renderer.

![Shop's dashboard with sales figures to check after signing in.](../../../art/dashboard-light.webp)

## Before you start

Finish [Test the shop](tests.md). Start on the development connection with the store migrations applied. Check that `bootstrap.Options` lists `console.New[models.User]()` and the panel in `Packages`.

## The doctor identifies configuration work

```shell
laravel halogen:doctor
```

Read the ability table for each resource. For orders, both View and Update should name `policies.UpdateOrder`. Look for findings about relationship keys, sortable columns and the files disk.

Compare the findings with the indexes on your [database engine](../reference/databases.md). For example, an index on `status, placed_at` helps with a status tab but doesn't lead with the customer key.

## The lists have supporting indexes

Generate the migration and keep its registered filename.

```shell
laravel make:migration index_the_lists_and_relations
```

Replace the function, importing `context` and `go.laravel.com/schema`. These are the indexes for the tutorial tables. Omit any that your engine already supplies.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/ship/3]{meta='title="database/migrations/index_the_lists_and_relations.go"'}

```shell
laravel migrate
laravel halogen:doctor
laravel halogen:doctor --strict
```

Strict mode exits with status `1` if findings remain. Read the report and resolve each one before promoting the build.

## The release contains its renderer

Build the starter application's frontend and the Go binary for your deployment system.

```shell
npm ci
npm run build
go build -o shop .
```

The renderer embeds its own scripts, styles, icons and fonts. The running panel needs no Node process. Deploy the binary with the application's `public/` directory, including the logos, and writable storage. Keep uploaded product photos across releases.

## Production has stable secrets and migrated storage

Generate a production key once with `./shop key:generate --show`. Store it in the deployment environment and keep it across releases so existing cookies and encrypted values remain readable. Supply the actual key, URL and database credentials for your installation.

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```

Keep the starter's jobs migration for the database queue. The doctor flags a synchronous production queue. Run the release commands on the production connection.

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

:::warning
Keep the development seeder and `migrate:fresh` out of production. Provision real team accounts with their own passwords and roles.
:::

## The server and worker use the release

Run the server under a process manager. Configure `SERVER_HOST`, `SERVER_PORT`, HTTPS and trusted proxies following [Laravel's deployment guide](https://laravel.com/go/docs/0.x/deployment).

```shell
./shop
```

Shipping runs during the request. If the application dispatches queued work, supervise a worker separately.

```shell
./shop queue:work
```

Restart the server and workers with each release. Check `/up`, then sign in at `/admin` over HTTPS. Open the dashboard and an order's **Items** tab. Verify that an admin can open the product form and that staff receive `403` at `/admin/products/create`.

## What you built

- Indexes for the store's lists and relationships.
- A release binary with the panel renderer.
- A deployment procedure with migration, inspection and role checks.

## Next

[Configure the panel's Content Security Policy](../deployment/csp.md)
