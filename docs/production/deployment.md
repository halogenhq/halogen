---
title: Deploy a panel
description: Build and deploy a panel binary with production settings, trusted proxies and hosts, workers and readiness checks.
type: how-to
related:
  - production/checklist
  - production/doctor
  - production/workers
  - production/files
  - production/realtime
prerequisites:
  - core-concepts/request-lifecycle
---

Deploy your panel as a release binary, with the environment and background processes it needs to serve users.

Before you start: run the panel's tests. [Ship it](../tutorial/ship.md) walks through Shop's release; the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment.md) covers the application server.

## Build one binary

```shell
cargo build --release
```

Shop's binary is `target/release/halogen-shop`. It contains your registered resources, pages and widgets, Halogen's views and translations, and the renderer embedded by `halogen-react`. The panel serves that renderer at `/vendor/halogen-react/`.

The embedded renderer needs no Node installation or frontend build in the host application. Build your application's own frontend, [custom theme](../extending/themes.md) or [asset module](../extending/asset-modules.md) using its own build instructions. A plugin can embed its module in its crate.

Halogen's default [Cargo features](../reference/cargo-features.md) are `xlsx`, `custom-components`, `generators` and `passkeys`. Disable those you don't use to reduce the dependencies compiled into the application.

## Put the files beside it

Deploy the binary alongside the application's `public/`, `resources/views/` and `storage/` directories. Halogen's embedded files need no publishing or cache command. Its asset route serves the renderer from the binary even if a copy exists in `public/vendor/halogen-react/`.

At boot, the panel checks the renderer's schema version and builds each resource's form and table. A renderer with a different schema version prevents boot. Update the crates together with `cargo update -p halogen -p halogen-react`.

Use durable shared storage for uploads and generated files. [Store uploads and files](files.md) explains which disks the web server and workers must share.

## Set the production environment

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
| `SESSION_DOMAIN` | For [tenant domains](../panels/tenant-domains.md), use their parent domain, such as `.example.com`, to share the login. |
| `BROADCAST_CONNECTION`, `REVERB_*` | Supply the credentials described in [Run realtime in production](realtime.md) when the panel broadcasts. |
| Plugin configuration | Supply every configuration section a registered plugin requires; missing sections prevent boot. |

[Configuration and environment](../reference/configuration.md) lists the settings.

## Trust the load balancer and the hosts

Configure the application's middleware to trust your load balancer's networks and accept the hosts that serve the panel:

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

Trusted proxies let `request.ip()` identify the client and let URL generation recognize HTTPS terminated at the proxy. Without them, failed logins from different clients share the proxy's throttle bucket. With several proxy hops, list the trusted networks: `"*"` can identify a proxy as the client. Laravel Cloud configures its proxy trust through the framework.

In production, the default host policy accepts `APP_URL`'s host and its subdomains. Other hosts receive `400 Bad Request`. An explicit `trust_hosts` list replaces that default, so include the application's host, each panel's domain and any tenant hosts.

Serve the panel over HTTPS. An HTTPS `APP_URL` makes the session cookie `Secure`. Browser history encryption and passkeys require a secure context.

## Deploy a release

Run these commands with production settings, after installing the release and before sending it traffic:

```shell
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
```

Run migrations from one server. [Check a release with `halogen:doctor`](doctor.md) explains how strict mode stops the deployment on findings or inspection errors.

Start the server in the application directory, or set `APP_BASE_PATH` to that directory:

```shell
./halogen-shop
```

Restart queue workers with each deployment so they execute the release's code. If the asset version changes, an open Inertia page reloads on its next visit.

Use `/up` for frequent load-balancer health checks. To inspect the database and storage before admitting traffic, enable the panel's [readiness probe](doctor.md#probe-a-release-before-it-takes-traffic).

## Run what the panel needs beside the server

| Process | Purpose |
|---|---|
| [Queue worker](workers.md#run-a-queue-worker) | Delivers queued mail, actions, exports, imports, broadcasts and discussion notifications. |
| [Scheduler and pruning](workers.md#schedule-halogenprune) | Runs `halogen:prune` and workflow maintenance. Invoke `schedule:run` every minute. |
| Reverb server | Delivers live updates for a panel configured with `broadcasting()`. |

Use a process manager or the hosting platform's managed processes to start and restart these services.

## Serve panels on their own hosts

Use [`Panel::domain`](../panels/multiple-panels.md) to serve a panel on a host of its own. Panels on different hosts can share the same path, including `/`. Their domain-qualified identities separate activity and broadcast channels.

Export directories also identify the panel by its URL. Moving a panel to another host or path leaves earlier export download links answering `404`.

## Troubleshooting

### Every user is locked out of the login after a few failures

Check proxy trust. If requests share the load balancer's address, they share its failed-login budget. Add its networks to `trust_proxies`.

### Emails and notifications link to `http://` or to the wrong host

Check the release's `APP_URL` and proxy trust. Generated links need the public host and the correct scheme.

### A panel's own host answers `400 Bad Request`

Add the panel's host to `trust_hosts`, keeping the application's host in the list too.

### Every user was logged out after a deploy

Check whether the release replaced `APP_KEY`. Configure all releases and servers to read the same environment key.

## See also

- Reference: [Production checklist](checklist.md)
- Concept: [Security](security.md)
- Reference: [`Panel`](../panels/index.md)
