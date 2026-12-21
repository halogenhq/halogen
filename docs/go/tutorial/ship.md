---
title: Deploy the shop
description: Inspect list indexes, build the application and run migrations, the server and queue workers with production settings.
type: tutorial
related:
  - reference/databases
  - test-and-deploy/security
  - reference/optional-features
prerequisites:
  - tutorial/tests
---

Take the tested store to production. You check its database with the doctor, index what its lists read, then build one binary that serves the panel with its renderer inside.

![Shop's dashboard with sales figures to check after signing in.](../../../art/dashboard-light.webp)

## Before you start

Finish [Test the shop](tests.md). Work on the development connection, with the store's migrations applied. `bootstrap.Options` lists `console.New[models.User]()` and the panel in `Packages`.

## The doctor identifies configuration work

Run the doctor on the development database:

```shell
laravel halogen:doctor
```

Each resource has a table of its abilities, with the policy method that decides each one. The orders' policy sets no View, so its `view` and `update` rows both name `OrderPolicy::update`. Below the tables, look for findings about relationships' keys, sortable columns and the files disk.

Weigh each finding against the indexes that your [database engine](../reference/databases.md) has. An index on `status, placed_at` serves a status tab, for example, but doesn't start with the customer's key, so a customer's orders still need their own.

## The lists have supporting indexes

Generate a migration, and keep the filename that it registers:

```shell
laravel make:migration index_the_lists_and_relations
```

Replace its function with these indexes of the tutorial's tables, importing `context` and `go.laravel.com/schema`. Leave out any that your engine already creates.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/ship/3]{meta='title="database/migrations/index_the_lists_and_relations.go"'}

Migrate, then run the doctor again, plainly and strictly:

```shell
laravel migrate
laravel halogen:doctor
laravel halogen:doctor --strict
```

With `--strict`, the command exits with status `1` while a finding remains. Resolve each one before you promote the build.

## The release contains its renderer

Build the starter application's frontend, then the Go binary for your deployment system:

```shell
npm ci
npm run build
go build -o shop .
```

The renderer embeds its scripts, styles, icons and fonts in the binary, so the running panel needs no Node process. Deploy the binary with the application's `public/` directory, logos included, and writable storage. Keep the uploaded product photos from one release to the next.

## Production has stable secrets and migrated storage

Generate the production key once, with `./shop key:generate --show`, and store it in the deployment environment. Keep it across releases, so that existing cookies and encrypted values stay readable. Give your installation's own key, URL and database credentials:

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
```

The database queue needs the starter's jobs migration, so keep it. The doctor reports a synchronous queue in production. Run the release's commands on the production connection:

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

:::warning
Keep the development seeder and `migrate:fresh` away from production. Create the team's real accounts, each with its own password and role.
:::

## The server and worker use the release

Run the server under a process manager. Set `SERVER_HOST`, `SERVER_PORT`, HTTPS and the trusted proxies as [Laravel's deployment guide](https://laravel.com/go/docs/0.x/deployment) describes.

```shell
./shop
```

Shipping an order runs during its request. When the application dispatches queued work, supervise a worker beside the server:

```shell
./shop queue:work
```

Restart the server and the workers with each release. Check `/up`, then sign in at `/admin` over HTTPS. Open the dashboard and an order's **Items** tab. An admin opens the product form, and a staff member gets `403` at `/admin/products/create`.

## What you built

- Indexes for the store's lists and relationships.
- A release binary that carries the panel's renderer.
- A release procedure that migrates, inspects and checks the roles.

## Next

[Configure the panel's Content Security Policy](../../test-and-deploy/security.md#csp)
