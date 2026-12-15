---
title: Deploy a panel
description: Build the binary, configure production access, hold traffic at the load balancer and admit it after release checks.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

A panel ships as one application binary, the runtime files beside it and the production services it relies on. The [framework deployment guide](https://laravel.com/go/docs/0.x/deployment) covers hosting the server, and [the write lifecycle](../concepts/writes.md) covers the background work that a panel queues.

## Build one binary

A release build embeds the renderer's bundle through `halogenhq.dev/halogen/react`, which serves it under `/vendor/halogen-react/`, and each plugin's asset modules, so the release needs neither a renderer build nor a Node runtime. Frontend code of your own, themes and asset modules build as their own instructions say.

```shell
GOOS=linux GOARCH=amd64 go build -o shop .
```

## Put the files beside it

Ship the application's `public` and `storage` directories with the binary, and start it from the directory that holds them, or set `APP_BASE_PATH`. The embedded panel assets need no publishing command. The renderer's schema version must match the server's, or the panel doesn't boot. Every server and worker reads uploads and generated files from the storage they share.

## Set the production environment

Production values come through the framework's configuration, from `.env` or the host's environment. Keep one `APP_KEY` across releases and instances: another key invalidates sessions and pending uploads, and can't decrypt the authenticator secrets stored under the old one. Set the public HTTPS URL before the queue sends links.

The access rule that `halogen:install` generates admits users only in the `local` and `testing` environments, so replace it with your rule of who belongs in the panel. Use a shared cache and a queue that workers read. Keep debug output off, since a server error's page shows the error's message in debug mode.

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
| `APP_NAME` | The panel's default brand and the suffix of its page titles; `BrandName` overrides it. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`. The installed access rule admits users only in `local` and `testing`, so supply your own. |
| `APP_KEY` | One key across servers and releases. It protects cookies, upload tokens, authenticator secrets and the URLs that the application signs. Rotating it invalidates sessions and pending uploads and leaves the stored authenticator secrets unreadable. |
| `APP_URL` | The public HTTPS URL. Links in emails and queued notifications start with it, and in production the application answers only its host and their subdomains. |
| `QUEUE_CONNECTION` | A connection that workers read. The doctor reports a `sync` default outside development. |
| `CACHE_STORE` | A store that every server and the console share, such as `database` or `redis`, which holds the throttles, the upload quotas, the one-time export links and the session lock. The default, `memory`, keeps each of them inside one process. |
| `SESSION_DRIVER` | A server-side store, such as `database` or `redis`, whose sessions the session lock serializes. The default, `cookie`, keeps the session in the browser and takes no lock. |
| `SESSION_DOMAIN` | For [tenant domains](../tenancy/domains.md), their parent domain, such as `.example.com`, so that one login serves them all. |
| `BROADCAST_CONNECTION`, `REVERB_*` | The credentials that [Run realtime in production](realtime.md) lists, when the panel broadcasts. |
| Plugin settings | Every variable that a listed plugin's `Install` requires; a missing or invalid one stops the start. |

## Trust the load balancer and the hosts

Trust the proxy networks that terminate HTTPS, and list the hosts that the application, its panels and its tenants answer on, in the `Middleware` option of `bootstrap/app.go`. A throttle that counts per client address sees the client's address only through a trusted proxy, and the proxy's own otherwise. An explicit host list replaces the framework's default, and a request for any other host gets `400`. HTTPS turns on secure cookies and the browser's history encryption.

::include[../../../go/examples/shop/docs/deployment/deployment/bootstrap/app.go#deployment/deployment/3]{meta='title="bootstrap/app.go"'}

## Run one request of a session at a time

The framework reads a session before a request and writes the whole of it back afterwards. Of two requests of one session that overlap, the one that finishes last writes back what it read before the other wrote: a save's toast disappears, or a logout comes undone when the bell's poll finishes after it. The panel holds a lock in the cache store around each request of a session, as Laravel's `Route::block()` does, so the second request reads what the first wrote.

A request waits up to 10 seconds for the lock and holds it for up to 10 seconds. One that waits longer answers `423 Locked` with `Retry-After: 1`. The renderer waits that second and sends the request once more, and shows a toast when the second try is refused too. A request that runs longer than the lock, such as a large upload, lets the next request of its session in.

| Setter | Default | Does |
|---|---|---|
| `SessionLock` | 10 seconds | How long a request holds the lock, at least a second |
| `SessionLockWait` | 10 seconds | How long a request waits for the lock; zero answers `423` at once |
| `WithoutSessionLock` | Lock on | Lets the requests of a session overlap |

A request without a session cookie takes no lock, nor does any request under the `cookie` session driver. The lock holds across servers when they share the cache store, while the `memory` store's locks hold inside one process.

## Hold the panels in maintenance

Laravel for Go has no maintenance mode: its [upgrade guide](https://github.com/laravel/go-framework/blob/0.x/docs/upgrade.md#maintenance-mode-has-been-removed) leaves a deploy's downtime to the load balancer or the hosting platform. Hold traffic there while the migrations run: drain the old instances, or answer the panels' paths with the platform's maintenance page, and admit the new release once its checks pass. A readiness probe that the load balancer reads, the panel's `ReadinessRoute`, keeps a release out of rotation until its database and storage pass the doctor's checks.

## Deploy a release

Hold traffic at the load balancer while the migrations run, run `halogen:doctor --strict` with the production configuration, and admit traffic once it passes. Start the binary from its application directory, or set `APP_BASE_PATH`. Restart the workers with every release. When the asset versions change, open Inertia pages reload on their next visit.

```shell
./shop migrate --force
./shop halogen:doctor --strict
```

```shell
./shop
```

Use `/up` for frequent liveness checks. A configured readiness route inspects the database and the storage during a deployment, and answers `503` until they pass, so a platform that waits for readiness admits the release once it's ready.

## Run what the panel needs beside the server

Keep the workers and the scheduler under process management. The queue carries mail, actions, exports, imports, notifications and broadcasts. Run `./shop schedule:work`, or `schedule:run` every minute, so the panel's hourly prune runs. A panel that broadcasts also needs a Reverb service that its browsers reach. [Run workers, scheduling and pruning](workers.md) covers each.

## Serve panels on their own hosts

`Panel.Domain` keeps a panel to its host. Panels on distinct domains may share a path, `/` included. A panel's ID also scopes its activity, its channels and where its generated files live, so moving a panel's host or path makes earlier export links answer `404`.

## Troubleshooting

Users locked out of the login together point to a proxy that isn't trusted. Email links on the wrong host point to the public URL or its scheme. A `400` on a panel's host points to a host missing from the trusted list. A release that logs everyone out may have replaced the encryption key. Toasts that say a request waited too long point to a request of the session that runs past the lock's wait, or to a cache store that answers slowly. Sessions that lose a save's toast point to the `cookie` session driver or the `memory` cache store across several servers.

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- Reference: [Console commands](../reference/commands.md)
