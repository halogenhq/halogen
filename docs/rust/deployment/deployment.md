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

A panel ships as one application binary, the runtime files beside it and the production services it relies on. The [framework deployment guide](https://laravel.com/rust/docs/0.x/deployment) covers hosting the server, and [the write lifecycle](../concepts/writes.md) covers the background work that a panel queues.

## Build one binary

A release build embeds the renderer's bundle through `halogen-react`, which serves it under `/vendor/halogen-react/`, so the release needs neither a renderer build nor a Node runtime. Frontend code of your own, themes and asset modules build as their own instructions say. The optional features you enable decide which dependencies the binary holds.

```shell
cargo build --release
```

## Put the files beside it

Ship the application's `public`, `resources/views` and `storage` directories with the binary. The embedded panel assets need no publishing command. The renderer's schema version must match the server's, or the panel doesn't boot. Every server and worker reads uploads and generated files from the storage they share.

## Set the production environment

Production values come through the framework's configuration. Keep one `APP_KEY` across releases and instances: another key invalidates sessions and pending uploads, and can't decrypt the authenticator secrets stored under the old one. Set the public HTTPS URL before users register passkeys or the queue sends links.

The access policy that the installer generates admits users only in the `local` and `testing` environments, so replace it with your rule of who belongs in the panel. Use a shared cache and a queue that workers read. Keep debug output off, since a write's error toast shows the error's message and source location in debug mode.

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
| `APP_NAME` | The panel's default brand and the suffix of its page titles; `Panel::brand_name` overrides it. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`. In debug mode a write's error toast shows the error's message and source location. The installed access policy admits users only in `local` and `testing`, so supply your own rule. |
| `APP_KEY` | One key across servers and releases. It protects cookies, upload tokens, authenticator secrets and the URLs that the application signs. Rotating it invalidates sessions and pending uploads and leaves the stored authenticator secrets unreadable. S3 presigned URLs use the storage credentials instead. |
| `APP_URL` | The public HTTPS URL. Links in emails and queued notifications start with it, and passkeys take its host as their relying party, so moving the host affects the passkeys that users registered. |
| `QUEUE_CONNECTION` | A connection that workers read. The doctor reports a `sync` default outside development. |
| `CACHE_STORE` | A store that every server and the console share, such as `database` or `redis`, which holds the throttles, the upload quotas, the one-time export links, the session lock and maintenance mode. The `memory` store keeps each of them inside one process. |
| `SESSION_DRIVER` | A server-side store, such as `database` or `redis`, whose sessions the session lock serializes. The `cookie` driver keeps the session in the browser and takes no lock. |
| `SESSION_DOMAIN` | For [tenant domains](../tenancy/domains.md), their parent domain, such as `.example.com`, so that one login serves them all. |
| `BROADCAST_CONNECTION`, `REVERB_*` | The credentials that [Run realtime in production](realtime.md) lists, when the panel broadcasts. |
| Plugin configuration | Every configuration section that a registered plugin requires; a missing section stops the boot. |

## Trust the load balancer and the hosts

Trust the proxy networks that terminate HTTPS, and list the hosts that the application, its panels and its tenants answer on. A throttle that counts per client address sees the client's address only through a trusted proxy, and the proxy's own otherwise. An explicit host list replaces the framework's default, and a request for any other host gets `400`. HTTPS turns on secure cookies, the browser's history encryption and passkeys.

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

The framework reads a session before a request and writes the whole of it back afterwards. Of two requests of one session that overlap, the one that finishes last writes back what it read before the other wrote: a save's toast disappears, or a logout comes undone when the bell's poll finishes after it. The panel holds a lock in the cache store around each request of a session, as Laravel's `Route::block()` does, so the second request reads what the first wrote.

A request waits up to 10 seconds for the lock and holds it for up to 10 seconds. One that waits longer answers `423 Locked` with `Retry-After: 1`. The renderer waits that second and sends the request once more, and shows a toast when the second try is refused too. A request that runs longer than the lock, such as a large upload, lets the next request of its session in.

| Method | Default | Does |
|---|---|---|
| `session_lock` | 10 seconds | How long a request holds the lock, at least a second |
| `session_lock_wait` | 10 seconds | How long a request waits for the lock; zero answers `423` at once |
| `without_session_lock` | Lock enabled | Lets the requests of a session overlap |

A request without a session cookie takes no lock, nor does any request under the `cookie` session driver. The lock holds across servers when they share the cache store, while the `memory` store's locks hold inside one process.

## Hold the panels in maintenance

`halogen:down` puts every panel of the application in maintenance mode, as Laravel's `down` does, and `halogen:up` ends it. Meanwhile each panel answers its requests with `503 Service Unavailable`: a page load gets the panel's maintenance page, an Inertia visit the same page as an Inertia response, and a request that expects JSON a JSON message. A visit from a page that is already open keeps the page and its form as they are, with a toast that the server is down for maintenance. The readiness route, the MCP endpoint and the OAuth endpoints answer a bare `503`, and `/up` stays live.

```shell
./halogen-shop halogen:down --with-secret --retry=60 --refresh=15
```

| Flag | Does |
|---|---|
| `--with-secret` | Generates a secret of 32 letters and digits and prints its URL, as Laravel's `--with-secret` does |
| `--secret <SECRET>` | Takes the secret you give, of letters, digits, `-` and `_`. Not with `--with-secret`. |
| `--retry <SECONDS>` | The `Retry-After` header of each `503` |
| `--refresh <SECONDS>` | The `Refresh` header, after which a browser reloads the maintenance page |

Opening the secret's URL under a panel's path, such as `/admin/{secret}`, sets an encrypted cookie that lets that browser past the maintenance page for 12 hours, and leads to the panel's home. The cookie lets the browser reach the panel, not past its login, and a later `halogen:down` with another secret stops every earlier cookie. Anyone who guesses the secret reaches the panel during the release, so let the command generate it rather than reuse a word of your own. The cache keeps only the secret's SHA-256 hash.

The mode is a marker in the default cache store, which the command writes and each panel request reads, so the web servers must read the console's store. The command refuses the `memory` and `discard` stores, which no server would read.

## Deploy a release

Hold the panels in maintenance while the migrations run, open the secret's URL that `halogen:down` printed to check the release in a panel, run `halogen:doctor --strict` with the production configuration, and end maintenance before admitting traffic. Start the binary from its application directory, or set `APP_BASE_PATH`. Restart the workers with every release. When the asset versions change, open Inertia pages reload on their next visit.

```shell
./halogen-shop halogen:down --with-secret --retry=60
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
./halogen-shop halogen:up
```

```shell
./halogen-shop
```

Use `/up` for frequent liveness checks. A configured readiness route inspects the database and the storage during a deployment, and answers `503` until `halogen:up`, so a platform that waits for readiness admits the release once maintenance ends.

## Run what the panel needs beside the server

Keep the workers and the scheduler under process management. The queue carries mail, actions, exports, imports, notifications and broadcasts. Run the scheduler every minute and schedule the pruning. A panel that broadcasts also needs a Reverb service that its browsers reach.

## Serve panels on their own hosts

`Panel::domain` keeps a panel to its host. Panels on distinct domains may share a path, `/` included. A panel's identity also scopes its activity, its channels and where its generated files live, so moving a panel's host or path makes earlier export links answer `404`.

## Troubleshooting

Users locked out of the login together point to a proxy that isn't trusted. Email links on the wrong host point to the public URL or its scheme. A `400` on a panel's host points to a host missing from the trusted list. A release that logs everyone out may have replaced the encryption key. Toasts that say a request waited too long point to a request of the session that runs past the lock's wait, or to a cache store that answers slowly. Panels that stay up after `halogen:down`, or down after `halogen:up`, point to servers that read another cache store than the console.

## See also

- Reference: [Production checklist](checklist.md)
- Reference: [Console commands](../reference/commands.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
