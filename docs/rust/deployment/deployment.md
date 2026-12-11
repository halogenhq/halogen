---
title: Deploy a panel
description: Build the binary, configure production access and admit traffic after release checks.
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

Deploy the application’s `public`, `resources/views` and `storage` directories alongside the binary. Embedded panel assets need no publishing command. Match renderer and server schema versions; a mismatch prevents boot. Share durable upload and generated-file storage between servers and workers.

## Set the production environment

Supply production values through the framework’s configuration. Keep `APP_KEY` stable across releases and instances: replacement invalidates sessions and uploads and prevents decryption of stored authenticator secrets. Set the public HTTPS URL before issuing passkeys or sending queued links.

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
```

| Setting | Production requirement |
|---|---|
| `APP_NAME` | The default panel brand and page-title suffix; `Panel::brand_name` overrides it. |
| `APP_ENV`, `APP_DEBUG` | Use `production` and `false`. Debug write-error toasts expose the error message and source location. The installed access policy admits users only in `local` and `testing`; supply your own production rule. |
| `APP_KEY` | Keep one stable key across servers and releases. It protects cookies, upload tokens, authenticator secrets and application-signed URLs. Rotating it invalidates sessions and pending uploads and prevents decryption of existing authenticator secrets. S3 presigned URLs use storage credentials instead. |
| `APP_URL` | Use the public HTTPS URL. Email and queued-notification links depend on it. Passkeys use its host as their relying party, so changing the host affects existing credentials. |
| `QUEUE_CONNECTION` | Use a worker-backed connection. The doctor reports a `sync` default outside development. |
| `CACHE_STORE` | Use a shared store across servers for throttles, upload quotas and one-time export links. |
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

## Deploy a release

Run migrations once, then run `halogen:doctor --strict` with production configuration before admitting traffic. Start the binary from its application directory or set `APP_BASE_PATH`. Restart workers with every release. Changed asset versions make open Inertia pages reload on their next visit.

Use `/up` for frequent liveness checks. A configured readiness route performs database and storage inspection during deployment.

```shell
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
```

```shell
./halogen-shop
```

## Run what the panel needs beside the server

Keep workers and the scheduler under process management. Queue work includes mail, actions, exports, imports, notifications and broadcasts. Invoke the scheduler every minute and schedule pruning. A broadcasting panel also needs a reachable Reverb service.

## Serve panels on their own hosts

`Panel::domain` restricts a panel to its host. Distinct domains may share a path, including `/`. Panel identity also scopes activity, channels and generated-file locations. Moving a panel’s host or path makes earlier export links return `404`.

## Troubleshooting

Shared login lockouts suggest incorrect proxy trust. Wrong email-link hosts suggest an incorrect public URL or scheme. A `400` on a panel host suggests a missing trusted host. A deployment that logs everyone out may have replaced the encryption key.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
