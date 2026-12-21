---
title: Deploy a panel
description: Build the binary, configure production access, hold the panels in maintenance, admit traffic after release checks and run on Laravel Cloud.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Ship the panel inside your application's binary, with its runtime files beside it, and check the migrated database before you admit traffic. The [Laravel Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment) covers the server itself.

## Build one binary

Build the application with the database driver and the optional features that your deployment uses.

```shell
cargo build --release
```

`halogen-react` embeds the renderer's bundle and serves it under `/vendor/halogen-react/`. The panel needs no renderer build of its own, and no Node process unless it [renders its pages on the server](server-rendering.md). Build your own frontend, themes and asset modules as their instructions say.

## Put the files beside it

Deploy `public`, `resources/views` and `storage` with the application. The embedded assets need no publishing step. The panel checks the renderer's schema version at boot.

Give each server and worker the same [uploads and generated files](files.md). A worker may finish a file that another server delivers later.

## Set the production environment

Replace the installer's access rule, which admits users only in the `local` and `testing` environments, with your [panel policy](../../users-and-access/index.md). Supply real credentials for the settings below, and set the public URL before the team registers passkeys or receives links by email.

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
CACHE_STORE=database
SESSION_DRIVER=database
```

| Setting | What depends on it |
|---|---|
| `APP_NAME` | The panel's default brand and the suffix of its page titles. `Panel::brand_name` overrides it. |
| `APP_ENV`, `APP_DEBUG` | Use `production` and `false`. In debug mode, a write's error can show its message and source location in a toast. |
| `APP_KEY` | Keep one key on every instance and across releases. Another key invalidates sessions, pending uploads and the URLs that the application signs, and can't decrypt the authenticator secrets stored under the old one. It also asks open forms to merge once where [a record's version](../../resources/lifecycle-hooks.md#add-a-save-counter) hashes its fields, and sends open lists' cursors to the first page. List the old key in `APP_PREVIOUS_KEYS` to keep all of them working. S3 signs its own URLs with the storage's credentials. |
| `APP_URL` | Use the public HTTPS origin, which links in emails and queued notifications start with. Changing the host affects the passkeys registered for it. |
| `QUEUE_CONNECTION` | Pick a connection that the workers read. The doctor flags `sync` outside development. |
| `CACHE_STORE` | Share a store such as `database` or `redis` across servers and console commands. It holds the maintenance marker, the throttles, the upload quotas, the one-time export links and the session locks. |
| `SESSION_DRIVER` | Use a server-side store such as `database` or `redis`, whose writes the session lock puts in order. The default, `cookie`, keeps the session in the browser, which drops one over 4 KB, and the doctor flags it outside development. |
| `SESSION_LIFETIME` | Set the minutes after which an [idle session](#run-one-write-of-a-session-at-a-time) ends, 120 unless set. |
| `SESSION_DOMAIN` | Set a common parent such as `.example.com` for one login across [tenant domains](../../users-and-access/tenant-pages.md). |
| `BROADCAST_CONNECTION`, `REVERB_*` | Supply the [broadcast service's settings](../../panels/realtime.md#production) for live updates. |
| Plugin settings | Provide every configuration section that a plugin requires before boot. |

## Trust the load balancer and the hosts

In `configure()`, add both calls to your `with_middleware` closure. Replace the example proxy range with the networks that terminate HTTPS, and list the application's, the panels' and the tenants' hosts.

::include[../../../rust/examples/shop/docs/deployment/src/deployment.rs#deployment/deployment/3]{meta='title="src/app.rs"'}

A trusted proxy lets the application recover the client's address for throttling and the HTTPS scheme for secure cookies. Without that trust, every visitor shares the proxy's address. The explicit host list replaces the default, and a request for any other host gets `400`. Serve the panel over HTTPS for passkeys and the browser's history encryption.

## Run one write of a session at a time

A request that writes the session reads the whole of it first and saves the whole of it at the end. When two overlap, the last to finish undoes what the other saved, such as a logout. So a form post, an action, a login, a visit to a page and a search or a filter on a list hold a cache lock while they use a server-side session. The maximum hold time and the wait are set apart.

| Panel method | Default | Effect |
|---|---|---|
| `session_lock` | 10 seconds | Sets the maximum hold time, at least one second |
| `session_lock_wait` | 10 seconds | Sets the wait for another write to finish. Zero refuses at once when the lock is taken. |
| `without_session_lock` | Locking on | Lets the writes of a session overlap |

A write that waits too long receives `423 Locked` with `Retry-After: 1`, and the renderer shows a toast. An action that outlives its lock can overlap the next write. Requests without a session cookie take no lock, and neither do sessions under the `cookie` driver. A `memory` cache's locks hold within one process.

The requests that the page sends by itself, such as a poll's or a deferred widget's, only read the session. They take no lock, run beside each other and beside a write, and save nothing. The toast of a save waits for the page that the save leads to.

The session ends `SESSION_LIFETIME` minutes after the last request that saved it, so it lasts while someone works in the panel and ends on time in a tab that only polls.

| Request | Extends the session |
|---|---|
| A visit to a page, a form post, an action, an autosave, a login | Yes |
| A search, a filter, a sort, a page or a tab that someone picks on a list | Yes |
| A poll, a live update, a badge, a deferred widget, a chart's filter, the rows that scrolling loads | No |
| Validation as someone types, an upload | No |
| A read that answers JSON, a discussion's messages, a broadcast channel's authorization | No |

The server refuses every request of an ended session, and what the user typed stays on the page.

| After the session ended | A page without an unsaved form | A page with one |
|---|---|---|
| A poll, or another request that the page sends by itself | Goes to the login page | Stays, with a toast that says that nothing is being saved |
| A save, an action, the validation of a field | Goes to the login page | Stays with what the user typed, under the same toast |
| A page, a search or a filter that the user picks | Goes to the login page | Goes to the login page |

The login leads back to the page. **Log in** on the toast opens it in another tab, and once the user is logged in there, the form saves. They choose its files again, since an upload belongs to [the session that sent it](../../forms/file-upload.md).

[Autosave](../../forms/drafts-and-autosave.md#autosave-the-edit-page) extends the session while someone types on the edit page. A user who logged in with **Remember me** is logged in again and goes on.

## Hold the panels in maintenance

`halogen:down` pauses every panel. The command writes a marker in the default cache store, so the web and the console processes need the same store, and it refuses `memory` and `discard`.

```shell
./halogen-shop halogen:down --with-secret --retry=60 --refresh=15
```

| Option | Effect |
|---|---|
| `--with-secret` | Generates 32 letters and digits and prints the bypass URL |
| `--secret <SECRET>` | Takes a secret of letters, digits, `-` and `_` in place of a generated one |
| `--retry <SECONDS>` | Sets `Retry-After` on the maintenance responses |
| `--refresh <SECONDS>` | Tells browsers when to reload the maintenance page |

Panel requests answer `503 Service Unavailable`. A full visit sees the maintenance page and a JSON request gets a message. An Inertia visit receives the maintenance page as an Inertia response, and a panel that's already open keeps the user's form and shows a maintenance toast. The readiness, MCP and OAuth endpoints answer a bare `503`. The application's `/up` stays live.

Open the printed URL under a panel's path, such as `/admin/{secret}`, to inspect the release. It sets an encrypted cookie for 12 hours and redirects to the panel's home, where you still log in. Protect the URL: the cache stores only its SHA-256 hash, and a new secret invalidates the older cookies.

## Deploy a release

Run the release's commands from the application's directory, or set `APP_BASE_PATH`. Hold the panels for the migrations, and run the [strict inspection](doctor.md) with the production configuration. Check the panel through the printed URL and resolve any findings before the last command.

```shell
./halogen-shop halogen:down --with-secret --retry=60
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
./halogen-shop halogen:up
```

For a panel that renders on the server, run `./halogen-shop halogen:ssr` next, and restart its Node process before the application.

Start or restart the application with the release's binary:

```shell
./halogen-shop
```

Restart the workers with the same release. Open Inertia pages reload on their next visit when the asset versions changed.

Use `/up` for frequent liveness checks. The optional [readiness route](doctor.md#probe-a-release-before-it-takes-traffic) checks the storage and the database. It answers `503` during maintenance, so end maintenance before you wait for readiness.

## Run what the panel needs beside the server

Supervise the [workers and the scheduler](workers.md). Workers deliver mail, actions, exports, imports, notifications and broadcasts. Run the scheduler every minute, with pruning registered. For live updates, provide a [Reverb service](../../panels/realtime.md#production) that the browsers reach. For pages rendered on the server, keep the [Node process](server-rendering.md#run-it-with-each-release) running on each host.

## Serve panels on their own hosts

`Panel::domain` keeps a panel to one host. Panels on different domains can share a path, `/` included. A panel's ID scopes its channels, its activity and its generated files. After you move a panel's host or path, its earlier export links answer `404`.

## Deploy to Laravel Cloud

[Laravel Cloud's Laravel Rust guide](https://laravel.com/cloud/docs/deploy-guides/laravel-rust) builds the binary with the frontend, runs the migrations in the deploy commands and starts the binary. It sets `APP_KEY`, `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` for each environment, and points its startup and readiness checks at `/up`. Its default build commands build the panel as well, since the renderer's crate embeds the bundle. Each build must finish within 15 minutes, and Cloud caches the compiled dependencies between builds of an environment.

Unless the application lists proxies of its own, Laravel trusts the proxy that calls it on Cloud: leave the proxy networks out there, and keep the host list. A panel needs these choices beside Cloud's:

| What | On Laravel Cloud |
|---|---|
| Cache | Attach a Valkey cache, which sets `CACHE_STORE=redis` and needs the `redis` feature, or set `CACHE_STORE=database`. Without either, each instance caches in its own memory, and the session locks, the throttles and the upload quotas hold on one instance alone. |
| Sessions | Set `SESSION_DRIVER` to `database`, or to `redis` beside a Valkey cache. |
| Files | Attach a private bucket as the environment's default disk, which the panel's files disk follows, and a public bucket named `public` for the files that fields publish. An instance's own disk is reset with each deploy and isn't shared. |
| Queue | Attach a managed queue, which sets `QUEUE_CONNECTION=cloud` and needs the `sqs` feature, or add a queue worker, which runs `queue:work`. |
| Scheduler | Turn on the **Scheduler** toggle of the App cluster or of a worker cluster, so that the prune runs. |
| Broadcasting | Attach a Reverb cluster, which sets `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables. |

Cloud runs the deploy commands before the release goes live, while the previous release still serves. Put the strict inspection after the migrations:

```shell
halogen-shop migrate --force
halogen-shop halogen:doctor --strict
```

To keep a release from taking traffic until its database and storage pass the doctor's checks, point the readiness check of the environment's health checks at the panel's readiness route, such as `/admin/ready`. Cloud runs the check every 30 seconds by default, and stops sending traffic to an instance that fails it. While the panels are held with `halogen:down`, the route answers `503` on every instance, so keep the readiness check on `/up` if you hold them there.

For pages rendered on the server, turn on **Use Inertia SSR** in the App cluster. Cloud then builds with `npm run build:ssr`, runs the SSR server beside the binary and sets `INERTIA_SSR=true`. Add `cargo run --release -- halogen:ssr` to the build commands after `cargo build --release`, and have your own entry hand the panel's pages to `halogen.js`, as [Share the process with your own pages](server-rendering.md#share-the-process-with-your-own-pages) shows. Cloud keeps what the build commands write, and drops what the deploy commands write.

## Troubleshooting

| Symptom | Check first |
|---|---|
| Several users hit a login throttle together | The trusted proxy networks and the client address that the application sees |
| Email links point at the wrong host | The scheme and host of `APP_URL` |
| Panel requests answer `400` | The explicit host list |
| Everyone loses their session on a release | The key on each instance |
| Toasts say that a request waited too long | Slow writes in the same session, and the cache's latency |
| Users are logged out while a page is open | `SESSION_LIFETIME`, which [polls and typing in a form don't extend](#run-one-write-of-a-session-at-a-time) |
| Maintenance commands have no visible effect | The cache store that the console and each server use |
| Uploads vanish after a deploy on Laravel Cloud | A bucket as the environment's default disk |

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- Reference: [Console commands](../../reference/commands.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
