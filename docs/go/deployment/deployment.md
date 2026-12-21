---
title: Deploy a panel
description: Build the binary, configure production access, hold traffic at the load balancer, admit it after release checks and run on Laravel Cloud.
type: how-to
related:
  - deployment/index
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

Ship the panel inside your application's binary, with the runtime files beside it and the production services it uses. Laravel Go's [deployment guide](https://laravel.com/go/docs/0.x/deployment) covers hosting the server, and [the write lifecycle](../../getting-started/how-it-works.md#writes) covers the background work that a panel queues.

## Build one binary

The release build embeds the renderer's bundle and each plugin's asset modules. `halogenhq.dev/halogen/react` serves the bundle under `/vendor/halogen-react/`, so the release needs no renderer build, and no Node runtime unless the panel [renders its pages on the server](server-rendering.md). Build your own frontend code, themes and asset modules as their instructions say.

```shell
GOOS=linux GOARCH=amd64 go build -o shop .
```

## Put the files beside it

Ship the application's `public` and `storage` directories with the binary. Start the binary from the directory that holds them, or set `APP_BASE_PATH`. The embedded assets need no publishing command.

The panel compares the renderer's schema version with the server's, and doesn't boot when they differ. Every server and worker reads uploads and generated files from the [storage](files.md) that they share.

## Set the production environment

The framework reads production values from `.env` or from the host's environment. The access rule that `halogen:install` writes admits users only in the `local` and `testing` environments, so replace it with [your own rule](../../users-and-access/index.md) of who belongs in the panel.

Keep one `APP_KEY` across releases and instances, use a shared cache and a queue that workers read, and set the public HTTPS URL before the queue sends links. Keep debug output off: in debug mode, a server error's page shows the error's message.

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

| Setting | In production |
|---|---|
| `APP_NAME` | The panel's default brand and the suffix of its page titles. `BrandName` overrides it. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`. The installed access rule admits users only in `local` and `testing`, so supply your own. |
| `APP_KEY` | One key across servers and releases. It protects cookies, upload tokens, authenticator secrets, list cursors and the URLs that the application signs. Another key invalidates sessions and pending uploads, and can't decrypt the authenticator secrets stored under the old one. It also asks open forms to merge once where [a record's version](../../resources/lifecycle-hooks.md#add-a-save-counter) hashes its fields, and sends open lists' cursors to the first page. List the old key in `APP_PREVIOUS_KEYS` to keep all of them working. |
| `APP_URL` | The public HTTPS URL. Links in emails and queued notifications start with it, and in production the application answers only its host and that host's subdomains. [Passkeys](../../users-and-access/mfa.md#offer-passkeys) belong to its domain, and a change of domain leaves them behind. |
| `QUEUE_CONNECTION` | A connection that workers read. The doctor reports a `sync` default outside development. |
| `CACHE_STORE` | A store that every server and the console share, such as `database` or `redis`. It holds the throttles, the upload quotas, the one-time export links and the session locks. The default, `memory`, keeps each of them inside one process. |
| `SESSION_DRIVER` | A server-side store, such as `database` or `redis`, whose writes the session lock puts in order. The default, `cookie`, keeps the session in the browser, which drops one over 4 KB, and takes no lock. The doctor flags it outside development. |
| `SESSION_LIFETIME` | The minutes after which an [idle session](#run-one-write-of-a-session-at-a-time) ends, 120 unless set. |
| `SESSION_DOMAIN` | For [tenant domains](../../users-and-access/tenant-pages.md), their parent domain, such as `.example.com`, so that one login serves them all. |
| `BROADCAST_CONNECTION`, `REVERB_*` | The credentials that [Run realtime in production](../../panels/realtime.md#production) lists, when the panel broadcasts. |
| Plugin settings | Every variable that a listed plugin's `Install` requires. A missing or invalid one stops the start. |

## Trust the load balancer and the hosts

In the `Middleware` option of `bootstrap/app.go`, trust the proxy networks that terminate HTTPS, and list the hosts that the application, its panels and its tenants answer on.

::include[../../../go/examples/shop/docs/deployment/deployment/bootstrap/app.go#deployment/deployment/3]{meta='title="bootstrap/app.go"'}

A throttle that counts per client address sees the client's address only through a trusted proxy. Without that trust, it sees the proxy's own address for every visitor. The explicit host list replaces the framework's default, and a request for any other host gets `400`. HTTPS turns on secure cookies and the browser's history encryption.

## Run one write of a session at a time

The framework reads a session before a request and saves all of it afterwards. When two writes of one session overlap, the one that finishes last saves what it read before the other wrote, which can undo a logout or lose a toast.

The panel holds a lock in the cache store around each request that writes the session, as Laravel's `Route::block()` does, so the second write reads what the first saved. A form post, an action, a login, a visit to a page and a search or a filter on a list write it. Each waits up to 10 seconds for the lock and holds it for up to 10 seconds. One that waits longer answers `423 Locked` with `Retry-After: 1`, and the renderer shows a toast. An action that runs longer than the lock lets the next write of its session in.

| Setter | Default | Does |
|---|---|---|
| `SessionLock` | 10 seconds | Sets how long a write holds the lock, at least a second |
| `SessionLockWait` | 10 seconds | Sets how long a write waits for the lock. Zero answers `423` at once. |
| `WithoutSessionLock` | Lock on | Lets the writes of a session overlap |

A request without a session cookie takes no lock, and neither does any request under the `cookie` session driver. The lock holds across servers that share the cache store, while the `memory` store's locks hold inside one process.

The requests that the page sends by itself, such as a poll's or a deferred widget's, only read the session. They take no lock, run beside each other and beside a write, and save nothing, so the toast of a save waits for the page that the save leads to.

The session ends `SESSION_LIFETIME` minutes after the last request that saved it. It lasts while someone works in the panel, and ends on time in a tab that only polls.

| Request | Extends the session |
|---|---|
| A visit to a page, a form post, an action, an autosave, a login | Yes |
| A search, a filter, a sort, a page or a tab that someone picks on a list | Yes |
| A poll, a live update, a badge, a deferred widget, a chart's filter, the rows that scrolling loads | No |
| Validation as someone types, an upload | No |
| A read that answers JSON, a discussion's messages, a broadcast channel's authorization | No |

Once the session has ended, the server refuses each of the page's requests, and a form that isn't saved keeps what the user typed.

| After the session ended | A page without an unsaved form | A page with one |
|---|---|---|
| A poll, or another request that the page sends by itself | Goes to the login page | Stays, with a toast that says that nothing is being saved |
| A save, an action, the validation of a field | Goes to the login page | Stays with what the user typed, under the same toast |
| A page, a search or a filter that the user picks | Goes to the login page | Goes to the login page |

The login leads back to the page. **Log in** on the toast opens it in another tab, and the form saves once the user is logged in there. A save takes only [the uploads of its own session](../../forms/file-upload.md), so they choose the form's files again.

[Autosave](../../forms/drafts-and-autosave.md#autosave-the-edit-page) extends the session while someone types on the edit page. A user who logged in with **Remember me** is logged in again and goes on.

## Hold the panels in maintenance

Laravel Go has no maintenance mode. Its [upgrade guide](https://github.com/laravel/go-framework/blob/0.x/docs/upgrade.md#maintenance-mode-has-been-removed) leaves a deploy's downtime to the load balancer or the hosting platform, so hold traffic there while the migrations run. Drain the old instances, or answer the panels' paths with the platform's maintenance page, and admit the new release once its checks pass.

The panel's `ReadinessRoute` gives the load balancer a [readiness probe](doctor.md#probe-a-release-before-it-takes-traffic). It keeps a release out of rotation until its database and storage pass the doctor's checks.

## Deploy a release

Run the release from the application's directory, or set `APP_BASE_PATH`. Hold traffic at the load balancer, run the migrations, and run the [strict inspection](doctor.md) with the production configuration.

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

For a panel that renders on the server, run `./shop halogen:ssr` next and restart its Node process.

Once the doctor passes, start the release's binary and admit traffic:

```shell
./shop
```

Restart the workers with every release. When the asset versions change, open Inertia pages reload on their next visit.

Use `/up` for frequent liveness checks. A configured readiness route inspects the database and the storage during a deployment and answers `503` until they pass, so a platform that waits for readiness admits the release once it's ready.

## Run what the panel needs beside the server

Keep the workers and the scheduler under process management. The queue carries mail, actions, exports, imports, notifications and broadcasts. Run `./shop schedule:work`, or `schedule:run` every minute, so that the panel's hourly prune runs. A panel that broadcasts also needs a Reverb service that its browsers reach, and one that renders on the server a [Node process](server-rendering.md#run-it-with-each-release) on each host. [Run workers, scheduling and pruning](workers.md) covers the queue and the schedule.

## Serve panels on their own hosts

`Panel.Domain` keeps a panel to one host. Panels on different domains may share a path, `/` included. A panel's ID scopes its activity, its channels and where its generated files live. After you move a panel's host or path, its earlier export links answer `404`.

## Deploy to Laravel Cloud

[Laravel Cloud's Laravel Go guide](https://laravel.com/cloud/docs/deploy-guides/laravel-go) builds the frontend and a binary named `app`, runs the migrations in the deploy commands and starts `./app`. It sets `APP_KEY`, `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` for each environment, and points its startup and readiness checks at `/up`. Its default build commands build the panel as well, since the renderer's package embeds the bundle, and each build must finish within 15 minutes.

Unless the application lists proxies of its own, Laravel trusts the proxy that calls it on Cloud: leave the proxy networks out there, and keep the host list. A panel needs these choices beside Cloud's:

| What | On Laravel Cloud |
|---|---|
| Cache | Attach a Valkey cache, which sets `CACHE_STORE=redis`, or set `CACHE_STORE=database`. Without either, each instance caches in its own memory, and the session locks, the throttles, the upload quotas and the prune's lock hold on one instance alone. |
| Sessions | Set `SESSION_DRIVER` to `database`, or to `redis` beside a Valkey cache. |
| Files | Attach a private bucket as the environment's default disk, which the panel's files disk follows, and a public bucket named `public` for the files that fields publish. An instance's own disk is reset with each deploy and isn't shared. |
| Queue | Attach a managed queue, which sets `QUEUE_CONNECTION=cloud`, or add a queue worker, which runs `./app queue:work database`. |
| Scheduler | Turn on the **Scheduler** toggle of the App cluster or of a worker cluster, so that each panel's hourly prune runs. |
| Broadcasting | Attach a Reverb cluster, which sets `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables. |

Cloud runs the deploy commands before the release goes live, while the previous release still serves, so Cloud holds the traffic that a load balancer holds elsewhere. Put the strict inspection after the migrations:

```shell
./app migrate --force
./app halogen:doctor --strict
```

To keep a release from taking traffic until its database and storage pass the doctor's checks, point the readiness check of the environment's health checks at the panel's readiness route, such as `/admin/ready`. Cloud runs the check every 30 seconds by default, and stops sending traffic to an instance that fails it. A release whose new instances never pass leaves the previous release serving.

For pages rendered on the server, turn on **Use Inertia SSR** in the App cluster. Cloud then runs the SSR server beside the binary and sets `INERTIA_SSR=true`. In the build commands, build your own pages with `npm run build:ssr` in place of `npm run build`, and add `./app halogen:ssr` after the binary's build. Have your own entry hand the panel's pages to `halogen.js`, as [Share the process with your own pages](server-rendering.md#share-the-process-with-your-own-pages) shows. Cloud keeps what the build commands write, and drops what the deploy commands write.

## Troubleshooting

| Symptom | Check first |
|---|---|
| Users are locked out of the login together | The proxy networks that the application trusts |
| Email links point at the wrong host | The public URL and its scheme |
| A panel's host answers `400` | The trusted host list |
| A release logs everyone out | The encryption key on each instance |
| Toasts say that a request waited too long | A write of the same session that runs past the lock's wait, or a slow cache store |
| A toast disappears when two tabs save at once | The `cookie` session driver, or the `memory` cache store across several servers |
| Users are logged out while a page is open | `SESSION_LIFETIME`, which [polls and typing in a form don't extend](#run-one-write-of-a-session-at-a-time) |
| Uploads vanish after a deploy on Laravel Cloud | A bucket as the environment's default disk |

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- Reference: [Console commands](../../reference/commands.md)
