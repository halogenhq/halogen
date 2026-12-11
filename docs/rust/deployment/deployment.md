---
title: Deploy a panel
description: Build the binary, configure production access, hold the panels in maintenance and admit traffic after release checks.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Release the panel as one application binary with its runtime files and production services. Read the [framework deployment guide](https://laravel.com/rust/docs/0.x/deployment) for hosting the server and [the write lifecycle](../concepts/writes.md) for background work.

## Build one binary

A release build embeds the renderer through `halogen-react`; its assets are served under `/vendor/halogen-react/`. The application needs no renderer build or Node runtime. Build application-owned frontend code, themes and asset modules according to their own instructions. Optional capabilities determine which dependencies enter the binary.

```shell
cargo build --release
```

## Put the files beside it

Deploy the application's `public`, `resources/views` and `storage` directories alongside the binary. Embedded panel assets need no publishing command. Match renderer and server schema versions; a mismatch prevents boot. Share durable upload and generated-file storage between servers and workers.

## Set the production environment

Supply production values through the framework's configuration. Keep `APP_KEY` stable across releases and instances: replacement invalidates sessions and uploads and prevents decryption of stored authenticator secrets. Set the public HTTPS URL before issuing passkeys or sending queued links.

The generated access policy admits only local and testing environments; replace it with your production membership rule. Use a shared cache and a worker-backed queue. Keep debug output disabled because write-error toasts can expose application details.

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

| Setting | Production requirement |
|---|---|
| `APP_NAME` | The default panel brand and page-title suffix; `Panel::brand_name` overrides it. |
| `APP_ENV`, `APP_DEBUG` | Use `production` and `false`. Debug write-error toasts expose the error message and source location. The installed access policy admits users only in `local` and `testing`; supply your own production rule. |
| `APP_KEY` | Keep one stable key across servers and releases. It protects cookies, upload tokens, authenticator secrets and application-signed URLs. Rotating it invalidates sessions and pending uploads and prevents decryption of existing authenticator secrets. S3 presigned URLs use storage credentials instead. |
| `APP_URL` | Use the public HTTPS URL. Email and queued-notification links depend on it. Passkeys use its host as their relying party, so changing the host affects existing credentials. |
| `QUEUE_CONNECTION` | Use a worker-backed connection. The doctor reports a `sync` default outside development. |
| `CACHE_STORE` | Use a store that every server and the console share, such as `database` or `redis`, for throttles, upload quotas, one-time export links, the session lock and maintenance mode. The `memory` store keeps each of them within one process. |
| `SESSION_DRIVER` | Use a server-side store, such as `database` or `redis`, which the session lock serializes. The `cookie` driver keeps the session in the browser and takes no lock. |
| `SESSION_DOMAIN` | For [tenant domains](../tenancy/domains.md), use their parent domain, such as `.example.com`, to share the login. |
| `BROADCAST_CONNECTION`, `REVERB_*` | Supply the credentials described in [Run realtime in production](realtime.md) when the panel broadcasts. |
| Plugin configuration | Supply every configuration section a registered plugin requires; missing sections prevent boot. |

## Trust the load balancer and the hosts

Trust the proxy networks that terminate HTTPS, and explicitly accept application, panel and tenant hosts. Client-IP throttles depend on correct proxy trust. An explicit host list replaces the framework default; rejected hosts receive `400`. HTTPS enables secure cookies, browser history encryption and passkeys.

```rust,standalone_crate {title="src/app.rs"}
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_middleware(|middleware, _| {
        middleware.trust_proxies(["10.0.0.0/8"]);
        middleware.trust_hosts(["shop.example.com", "*.shop.example.com"]);
    })
}
# fn main() {}
```

## Run one request of a session at a time

The framework reads a session before a request and writes the whole of it back after, so of two requests of one session that overlap, the one that ends last writes back what it read before the other wrote. A save's toast is lost, or a logout comes undone when the bell's poll ends after it. The panel holds a lock in the cache store around each request of a session, as Laravel's `Route::block()` does, so that the second request reads what the first wrote.

A request waits up to 10 seconds for the lock, and the lock lasts up to 10 seconds. A request that waits longer answers `423 Locked` with `Retry-After: 1`, which the renderer waits out before it sends the request once more, and then shows as a toast. A request that runs longer than the lock, such as a large upload, lets the next request of its session in.

| Method | Default | Does |
|---|---|---|
| `session_lock` | 10 seconds | How long a request holds the lock, at least a second |
| `session_lock_wait` | 10 seconds | How long a request waits for the lock; zero answers `423` at once |
| `without_session_lock` | Lock enabled | Lets the requests of a session overlap |

A request without a session cookie, and every request with the `cookie` session driver, takes no lock. The lock holds across servers when the cache store is one that they share: the `memory` store's locks hold within one process.

## Hold the panels in maintenance

`halogen:down` puts every panel of the application in maintenance mode, as Laravel's `down` does, and `halogen:up` ends it. In maintenance, a panel answers each request with `503 Service Unavailable`: a page load gets the panel's maintenance page, an Inertia visit gets the same page as an Inertia response, and a request that expects JSON gets a JSON message. A visit from an open page keeps the page and the form as they are, with a toast that the server is down for maintenance. The readiness route, the MCP endpoint and the OAuth endpoints answer a bare `503`, and `/up` stays live.

```shell
./halogen-shop halogen:down --secret=deploy-4f1c --retry=60 --refresh=15
```

| Flag | Does |
|---|---|
| `--secret <SECRET>` | Opening `{panel}/{secret}`, such as `/admin/deploy-4f1c`, sets an encrypted cookie that lets that browser through for 12 hours, and leads to the panel's home. Letters, digits, `-` and `_`. A later `halogen:down` with another secret stops the earlier cookies. |
| `--retry <SECONDS>` | The `Retry-After` header of each `503` |
| `--refresh <SECONDS>` | The `Refresh` header, after which a browser reloads the maintenance page |

The mode is a marker in the default cache store, which the command writes and each panel request reads, so the web servers must share the console's store. The command refuses the `memory` and `discard` stores, which no server would read.

## Deploy a release

Hold the panels in maintenance while the migrations run, then run `halogen:doctor --strict` with production configuration and end maintenance before admitting traffic. Start the binary from its application directory or set `APP_BASE_PATH`. Restart workers with every release. Changed asset versions make open Inertia pages reload on their next visit.

```shell
./halogen-shop halogen:down --retry=60
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
./halogen-shop halogen:up
```

```shell
./halogen-shop
```

Use `/up` for frequent liveness checks. A configured readiness route performs database and storage inspection during deployment, and answers `503` until `halogen:up`, so a platform that waits for readiness admits the release once maintenance ends.

## Run what the panel needs beside the server

Keep workers and the scheduler under process management. Queue work includes mail, actions, exports, imports, notifications and broadcasts. Invoke the scheduler every minute and schedule pruning. A broadcasting panel also needs a reachable Reverb service.

## Serve panels on their own hosts

`Panel::domain` restricts a panel to its host. Distinct domains may share a path, including `/`. Panel identity also scopes activity, channels and generated-file locations. Moving a panel's host or path makes earlier export links return `404`.

## Troubleshooting

Shared login lockouts suggest incorrect proxy trust. Wrong email-link hosts suggest an incorrect public URL or scheme. A `400` on a panel host suggests a missing trusted host. A deployment that logs everyone out may have replaced the encryption key. Toasts that say a request waited too long suggest a request of the session that runs past the lock's wait, or a cache store that answers slowly. Panels that stay up after `halogen:down`, or stay down after `halogen:up`, suggest servers that read another cache store than the console.

## See also

- Reference: [Production checklist](checklist.md)
- Reference: [Console commands](../reference/commands.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
