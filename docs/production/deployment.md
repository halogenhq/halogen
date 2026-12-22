---
title: Deployment
description: Build your application, set it up for production and check a release before your team uses it.
type: how-to
related:
  - production/queues-and-files
  - production/performance
  - production/security
  - production/health-checks
  - panels/realtime
---

## Introduction

A Halogen panel is part of your Laravel application, so you deploy the two together. This page covers what the panel adds. For the server itself, read :rust[[Laravel's deployment guide](https://laravel.com/rust/docs/0.x/deployment)]:go[[Laravel's deployment guide](https://laravel.com/go/docs/0.x/deployment)].

If you are short on time, start with the [checklist](#checklist) at the end.

## Building the application

If you have a theme or components of your own, build your frontend first. Then build the release binary:

:::rust
```sh
npm run build
cargo build --release --locked
```

Copy the binary, such as `target/release/halogen-shop`, to the server. Send the files your application reads with it, such as `public` and your views.
:::

:::go
```sh
npm run build
go build -o shop .
```

Copy the binary, `shop` here, to the server. Send any files your application reads from the disk with it, such as `public`.
:::

The panel's own scripts and styles are inside the binary. You only need Node on the server for [server rendering](performance.md#server-rendering).

Start the binary in your application's directory. If your process manager starts it somewhere else, set `APP_BASE_PATH` to that directory. Your application also needs a `storage` directory it can write to.

## Setting the environment

Most of the production settings are ordinary Laravel ones. These matter to the panel:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
APP_KEY=base64:...

SESSION_DRIVER=database
SESSION_SECURE_COOKIE=true
CACHE_STORE=database
QUEUE_CONNECTION=database
```

- `APP_NAME` is the panel's name, unless you set another with :rust[`brand_name`]:go[`BrandName`].
- `APP_URL` is the address in your emails and notifications. Use the public one, with `https`.
- `APP_KEY` must be the same on every server and stay the same between releases. To change it, keep the old key in `APP_PREVIOUS_KEYS`.

You also need `DATABASE_URL` and the settings your [plugins](../plugins/index.md) ask for.

## Trusting your proxy and hosts

A load balancer usually stands in front of your application. Tell Laravel which networks it uses, so that your logs and rate limits see the real visitor. Also list the hosts your application answers:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#test-and-deploy/deployment/3]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/bootstrap/app.go#test-and-deploy/deployment/3]{meta='title="bootstrap/app.go"'}

Replace `10.0.0.0/8` with your load balancer's networks. A request for a host that isn't on the list gets a `400` response. If your [tenants have domains of their own](../users/tenant-domains-and-billing.md), include those too.

### Giving the panel its own domain

By default, the panel answers on every host. :rust[Its address is `/admin`.]:go[Its address is its ID, so a panel named `admin` opens at `/admin`.] You may give it a host of its own using the :rust[`domain`]:go[`Domain`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#production/deployment/domain]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/admin/domain.go#production/deployment/domain]{meta='title="admin/panel.go"'}

With the path `/`, the panel opens at `https://admin.shop.example.com`. The links in its emails use this host too. Two panels may share a domain if their paths differ.

The domain must also be a host that Laravel trusts. By default, those are `APP_URL`'s host and its subdomains. Add any other domain to `TrustHosts`, as above, or its pages answer `400`.

## Sharing sessions between servers

If you run more than one server, keep sessions and the cache in a store they all reach, such as `database` or `redis`. The `SESSION_LIFETIME` variable sets how many minutes a session lasts without use. Set `SESSION_DOMAIN` only when several subdomains share one login.

Opening a page, saving, or searching and filtering a list keeps a session alive. Work that only reads doesn't, such as the global search, the options of a select and a page that refreshes itself. When a session ends, your team logs in again and chooses any unsaved files again.

### Waiting for another request

Two requests of one session could overwrite each other's changes, such as a message or a logout. Halogen therefore handles page visits and saves of a session one at a time. Each one holds the session for up to 10 seconds, and the next one waits up to 10 seconds.

You may change both times using :rust[`session_lock` and `session_lock_wait`]:go[`SessionLock` and `SessionLockWait`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#production/deployment/session-lock]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/admin/panel.go#production/deployment/session-lock]{meta='title="admin/panel.go"'}

If the wait runs out, the user sees a message and the response is `423`. Its `Retry-After` header asks the browser to wait one second. A wait of zero answers at once. A request that takes longer than the lock may still overlap the next one, so keep the lock above your slowest save. It can't be shorter than one second.

The lock needs a cache that all your servers share. Sessions kept in a cookie have no lock.

:::warning
You may turn the lock off using :rust[`without_session_lock`]:go[`WithoutSessionLock`]. Two requests at once can then undo each other, which may lose a message or bring back a session that logged out.
:::

## Releasing a version

A release usually changes the database, so take the panel out of use while you migrate.

### Pausing the panel

:::rust
The `halogen:down` command shows a maintenance page on every panel. You may tell browsers when to try again and how often to refresh the page:

```sh
./halogen-shop halogen:down --retry=60 --refresh=15 --with-secret
```

The panels answer `503` until you bring them back, while `/up` keeps answering. These options change what visitors get:

| Option | Does |
|---|---|
| `--retry` | Set the `Retry-After` header, in seconds. |
| `--refresh` | Reload the maintenance page after this many seconds. |
| `--with-secret` | Print an address that lets you in during maintenance. |
| `--secret` | Choose the secret in that address yourself, from letters, digits, `-` and `_`. |

If you open the secret address, your browser may use the panel for 12 hours. Share it only with the people who check the release.

The command writes to your cache, so the web server and the console must share one. It refuses the `memory` and `discard` stores.
:::

:::go
Halogen for Laravel Go has no maintenance command. Take your servers out of the load balancer, and let your platform show its own maintenance page.
:::

### Checking the release

Then migrate the database once and run the [health checks](health-checks.md):

:::rust
```sh
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
```

If the checks find nothing, bring the panels back and restart your queue workers:

```sh
./halogen-shop halogen:up
./halogen-shop queue:restart
```
:::

:::go
```sh
./shop migrate --force
./shop halogen:doctor --strict
```

If the checks find nothing, put your servers back in the load balancer and restart your queue workers:

```sh
./shop queue:restart
```
:::

Your load balancer may use `/up` to see that the application is running. To see that the panel is ready too, use its [readiness route](health-checks.md#checking-a-server-before-it-gets-traffic). Send visitors to a server only after this route answers `204`.

## Deploying to Laravel Cloud

On Laravel Cloud, turn on the scheduler and keep files in buckets, since a server's own disk doesn't last.

:::rust
For the queue, use a managed queue with Laravel's `sqs` feature, or run a worker. If you use Valkey, turn on the `redis` feature.
:::

:::go
For the queue, use a managed queue through the `cloud` connection, or run a worker.
:::

## Production checklist [#checklist]

Before your team uses the panel, check that:

- The application runs with `APP_ENV=production` and `APP_DEBUG=false`, over HTTPS with `SESSION_SECURE_COOKIE=true`.
- You have [created the first administrator](#creating-the-first-administrator) and can log in.
- Your own rule decides [who may enter the panel](../users/index.md), instead of the one the installer wrote for local work.
- Your [tests](../testing/index.md) open every page as each role, and one tenant can't reach another's records.
- A [queue worker and the scheduler](queues-and-files.md) are running, and they restart with each release.
- The [private disk](queues-and-files.md#files) isn't public, and all your servers share it.
- [Live updates](../panels/realtime.md) reach the browser, if you use them, through `BROADCAST_CONNECTION` and the `REVERB_*` settings.
- The [content security policy](security.md#csp) allows every address your panel loads images or scripts from.
- `halogen:doctor --strict` finds nothing.
- You can restore the database from a backup, and somebody hears about errors.

## Available methods

These methods go on the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Domain | `domain` | `Domain` | Answer on one host. |
| Address | `path` | `Path` | Change where the panel opens on its host. |
| Longest hold | `session_lock` | `SessionLock` | Set how long a request may hold its session. |
| Longest wait | `session_lock_wait` | `SessionLockWait` | Set how long the next request waits. |
| No lock | `without_session_lock` | `WithoutSessionLock` | Let requests of one session overlap. |
