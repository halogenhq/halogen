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

A Halogen panel is part of your Laravel application, so you deploy the two together. This page covers what the panel adds. For the server itself, read :rust[[Laravel's deployment guide](https://laravel.com/rust/docs/0.x/deployment)]:go[[Laravel's deployment guide](https://laravel.com/go/docs/0.x/deployment)]:php[[Laravel's deployment guide](https://laravel.com/docs/deployment)].

If you are short on time, start with the [checklist](#checklist) at the end.

## Building the application

If you have a theme or components of your own, build your frontend first. Then :rust[build the release binary]:go[build the release binary]:php[install the packages and cache what doesn't change until the next release]:

:::rust
```sh
npm run build
cargo build --release --locked
```

Copy the binary, such as `target/release/shop`, to the server. Send the files your application reads with it, such as `public`, your views and the translations in `lang`.
:::

:::go
```sh
npm run build
go build -o shop .
```

Copy the binary, `shop` here, to the server. Send any files your application reads from the disk with it, such as `public`.
:::

:::php
```sh
npm run build
composer install --no-dev --optimize-autoloader
php artisan vendor:publish --tag=halogen-assets --force
php artisan optimize
```

The third command copies the panel's scripts and styles to `public/vendor`, so that your web server sends them without starting PHP. You only need Node on the server for [server rendering](performance.md#server-rendering).

The last command caches your configuration, events, routes and views, and your panels with them. It checks every panel first. If a panel has a problem, such as a policy that is missing, the command fails and tells you what to fix. Run it on the server, or with the same environment, because the cache holds the values of that environment.

A field or a widget may read your database when the panel is built. In that case, migrate before you run `php artisan optimize`.

If you use Octane, reload its workers after each release with `php artisan octane:reload`. A worker keeps the code that it started with.
:::

:::rust
The binary has the name of your package. These pages call it `shop`, and run its commands as `./shop migrate`.

The panel's own scripts and styles are inside the binary. You only need Node on the server for [server rendering](performance.md#server-rendering).

Start the binary in your application's directory. If your process manager starts it somewhere else, set `APP_BASE_PATH` to that directory. Your application also needs a `storage` directory it can write to.
:::

:::go
The `-o` option names the binary. These pages call it `shop`, and run its commands as `./shop migrate`.

The panel's own scripts and styles are inside the binary. You only need Node on the server for [server rendering](performance.md#server-rendering).

Start the binary in your application's directory. If your process manager starts it somewhere else, set `APP_BASE_PATH` to that directory. Your application also needs a `storage` directory it can write to.
:::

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

- `APP_NAME` is the panel's name, unless you set another with :rust[`brand_name`]:go[`BrandName`]:php[`brandName`].
- `APP_URL` is the address in your emails and notifications. Use the public one, with `https`. The [identity provider](../ai-and-api/oauth.md#enterprise) of your company uses it too.
- `APP_KEY` must be the same on every server and stay the same between releases. To change it, keep the old key in `APP_PREVIOUS_KEYS`.

You also need :rust[`DATABASE_URL`]:go[`DATABASE_URL`]:php[the `DB_*` variables of your database] and the settings your [plugins](../plugins/index.md) ask for.

## Trusting your proxy and hosts

A load balancer usually stands in front of your application. Tell Laravel which networks it uses, so that your logs and rate limits see the real visitor. Also list the hosts your application answers:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#test-and-deploy/deployment/3]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/bootstrap/app.go#test-and-deploy/deployment/3]{meta='title="bootstrap/app.go"'}

::include[../../php/examples/shop/docs/bootstrap/app.php#test-and-deploy/deployment/3]{meta='title="bootstrap/app.php"'}

Replace `10.0.0.0/8` with your load balancer's networks. A request for a host that isn't on the list gets a `400` response. If your [tenants have domains of their own](../users/tenant-domains-and-billing.md), include those too.

### Giving the panel its own domain

By default, the panel answers on every host. :rust[Its address is `/admin`.]:go[Its address is its ID, so a panel named `admin` opens at `/admin`.]:php[Its address is its ID, so a panel named `admin` opens at `/admin`.] You may give it a host of its own using the :rust[`domain`]:go[`Domain`]:php[`domain`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#production/deployment/domain]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/admin/domain.go#production/deployment/domain]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Production/OwnDomain/AdminPanelProvider.php#production/deployment/domain]{meta='title="app/Providers/AdminPanelProvider.php"'}

With the path `/`, the panel opens at `https://admin.shop.example.com`. The links in its emails use this host too. Two panels may share a domain if their paths differ.

:rust[The domain must also be a host that Laravel trusts. By default, those are `APP_URL`'s host and its subdomains. Add any other domain to `TrustHosts`, as above, or its pages answer `400`.]:go[The domain must also be a host that Laravel trusts. By default, those are `APP_URL`'s host and its subdomains. Add any other domain to `TrustHosts`, as above, or its pages answer `400`.]:php[If you list your hosts with `trustHosts`, as above, the domain must be one that Laravel trusts, or its pages answer `400`. `APP_URL`'s host and its subdomains always are.]

## Sharing sessions between servers

If you run more than one server, keep sessions and the cache in a store they all reach, such as `database` or `redis`. The `SESSION_LIFETIME` variable sets how many minutes a session lasts without use. Set `SESSION_DOMAIN` only when several subdomains share one login.

Opening a page, saving, or searching and filtering a list keeps a session alive. Work that only reads doesn't, such as the global search, the options of a select and a page that refreshes itself. When a session ends, your team logs in again and chooses any unsaved files again.

### Waiting for another request

Two requests of one session could overwrite each other's changes, such as a message or a logout. Halogen therefore handles page visits and saves of a session one at a time. Each one holds the session for up to 10 seconds, and the next one waits up to 10 seconds.

You may change both times using :rust[`session_lock` and `session_lock_wait`]:go[`SessionLock` and `SessionLockWait`]:php[`sessionLock` and `sessionLockWait`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#production/deployment/session-lock]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/admin/panel.go#production/deployment/session-lock]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Production/Locked/AdminPanelProvider.php#production/deployment/session-lock]{meta='title="app/Providers/AdminPanelProvider.php"'}

If the wait runs out, the user sees a message and the response is `423`. Its `Retry-After` header asks the browser to wait one second. A wait of zero answers at once. A request that takes longer than the lock may still overlap the next one, so keep the lock above your slowest save. It can't be shorter than one second.

The lock needs a cache that all your servers share. Sessions kept in a cookie have no lock.

:::warning
You may turn the lock off using :rust[`without_session_lock`]:go[`WithoutSessionLock`]:php[`withoutSessionLock`]. Two requests at once can then undo each other, which may lose a message or bring back a session that logged out.
:::

## Releasing a version

A release usually changes the database, so take the panel out of use while you migrate.

### Pausing the panel

:::rust
The `halogen:down` command shows a maintenance page on every panel. You may tell browsers when to try again and how often to refresh the page:

```sh
./shop halogen:down --retry=60 --refresh=15 --with-secret
```

The panels answer `503` until you bring them back, while `/up` keeps answering.
:::

:::go
The `halogen:down` command shows a maintenance page on every panel. You may tell browsers when to try again and how often to refresh the page:

```sh
./shop halogen:down --retry=60 --refresh=15 --with-secret
```

The panels answer `503` until you bring them back, while `/up` keeps answering.
:::

:::php
Laravel's `down` command shows a maintenance page on your whole application, with its panels. You may tell browsers when to try again and how often to refresh the page:

```sh
php artisan down --retry=60 --refresh=15 --with-secret
```

Your application answers `503` until you bring it back, while `/up` keeps answering.
:::

These options change what visitors get:

| Option | Does |
|---|---|
| `--retry` | Set the `Retry-After` header, in seconds. |
| `--refresh` | Reload the maintenance page after this many seconds. |
| `--with-secret` | Print an address that lets you in during maintenance. |
| `--secret` | Choose the secret in that address yourself. |

If you open the secret address, your browser may use the panel for 12 hours. Share it only with the people who check the release. :rust[A secret takes letters, digits, `-` and `_`.]:go[A secret takes letters, digits, `-` and `_`.]

:::rust
The command writes to your cache, so the web server and the console must share one. It refuses the `memory` and `discard` stores. The rest of your application stays up. To pause your own pages too, let your platform show a maintenance page.
:::

:::go
The command writes to your cache, so the web server and the console must share one. It refuses the `memory` and `discard` stores. The rest of your application stays up. To pause your own pages too, let your platform show a maintenance page.
:::

:::php
The command writes a file on the server where it runs. If you have several servers, keep this state in a cache they share, so that one command pauses them all:

```ini
APP_MAINTENANCE_DRIVER=cache
APP_MAINTENANCE_STORE=database
```
:::

### Checking the release

Then migrate the database once and run the [health checks](health-checks.md):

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

If the checks find nothing, bring the panels back and restart your queue workers:

:::rust
```sh
./shop halogen:up
./shop queue:restart
```
:::

:::go
```sh
./shop halogen:up
./shop queue:restart
```
:::

:::php
```sh
php artisan up
php artisan queue:restart
```
:::

### Running two versions at once

If you replace your servers one by one, two versions answer behind one address for a while. A page from one version may then ask for a script that only the other has. When the server finds that a visitor's page belongs to another version, it asks the browser to load the page in full. With two versions, this can happen on several visits in a row, and unsaved changes in a form may be lost.

The simplest answer is to pause the panel, as above, until every server has the same version. If you can't pause it:

- Keep each visitor on one server with your load balancer's sticky sessions, or switch all traffic from the old servers to the new ones at once.
- Migrate the database first, and only add to it. Remove a column in a later release, once no server reads it.
- Restart the workers last. A job from the old version may still be waiting in the queue, so don't rename what it reads in the same release.

Your load balancer may use `/up` to see that the application is running. To see that the panel is ready too, use its [readiness route](health-checks.md#checking-a-server-before-it-gets-traffic). Send visitors to a server only after this route answers `204`.

## Using a CDN

A CDN may keep the panel's own files. It must never keep a page, because a page holds what one user may see. Let it follow the `Cache-Control` header, which Halogen sets on its files, and never keep a response that has none:

| Address | A CDN may keep it |
|---|---|
| `/vendor/halogen-…`, with a version in the address | For a year. The address changes with the file. |
| `/vendor/halogen-…`, without a version | Only if it asks the server each time |
| `/admin/lang/…`, the panel's words | The same as the files above |
| Every other address of the panel, with its API and MCP server | Never |

Don't add a rule such as "cache everything" for the panel's address. One address of the panel answers with a page or with JSON, depending on the request's headers. A CDN that ignores this shows JSON to a visitor, or one user's records to another.

Two more settings matter:

- Turn off anything that rewrites HTML or scripts. It breaks the [content security policy](security.md#csp).
- List the CDN's networks beside your load balancer's when you [trust your proxy](#trusting-your-proxy-and-hosts), or every visitor counts as one in your rate limits.

## Creating the first administrator

A new production database has no users, so nobody can log in yet. After the first migration, create your own account on the server:

:::rust
```sh
./shop make:halogen-user --name "Olivia Martin" --email olivia@example.com --role admin --verified
```
:::

:::go
```sh
./shop make:halogen-user --name "Olivia Martin" --email olivia@example.com --role admin --verified
```
:::

:::php
```sh
php artisan make:halogen-user --name="Olivia Martin" --email=olivia@example.com --set=role=admin --verified
```
:::

The command asks for the password, so that it doesn't stay in your shell's history. Pass whatever your panel's [access rule](../users/index.md) reads. In this example, that is the role. If your users have an `is_admin` column instead, pass :rust[`--is-admin`]:go[`--is-admin`]:php[`--set=is_admin=1`].

If no panel would let the user in, the command creates nothing and says so. The usual cause is the rule that the installer wrote, which lets nobody in outside local work. [Write your own](../getting-started/installation.md#choosing-who-may-open-the-panel), release it, and run the command again.

Create the rest of your team in the panel, or let them [register](../users/registration.md).

## Deploying to Laravel Cloud

On Laravel Cloud, turn on the scheduler and keep files in buckets, since a server's own disk doesn't last.

:::rust
For the queue, use a managed queue with Laravel's `sqs` feature, or run a worker. If you use Valkey, turn on the `redis` feature.
:::

:::go
For the queue, use a managed queue through the `cloud` connection, or run a worker.
:::

:::php
For the queue, use a managed queue or run a worker. Add `php artisan optimize` to your build commands, and `php artisan migrate --force` to your deploy commands.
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
:php[- `php artisan optimize` runs in each release, and Octane's workers reload after it.]
- `halogen:doctor --strict` finds nothing.
- You can restore the database from a backup, and somebody hears about errors.

## Available methods

These methods go on the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Domain | `domain` | `Domain` | `domain` | Answer on one host. |
| Address | `path` | `Path` | `path` | Change where the panel opens on its host. |
| Longest hold | `session_lock` | `SessionLock` | `sessionLock` | Set how long a request may hold its session. |
| Longest wait | `session_lock_wait` | `SessionLockWait` | `sessionLockWait` | Set how long the next request waits. |
| No lock | `without_session_lock` | `WithoutSessionLock` | `withoutSessionLock` | Let requests of one session overlap. |
