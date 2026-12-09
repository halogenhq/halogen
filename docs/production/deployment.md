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

Put a panel in front of its users: one release binary, a production environment, and the processes that run beside the server.

Before you start: the panel works on your machine, and its tests pass. [Ship it](../tutorial/ship.md) takes Shop through the same steps, and the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment.md) covers the server, the migrations, the queue workers and the scheduler of any application. This page covers what a panel adds to them.

## Build one binary

```shell
cargo build --release
```

Cargo writes the binary to the target directory’s `release/` folder. Shop’s package produces `halogen-shop`; deploy that binary with the commands below. It holds every panel of the application whole:

- the renderer's crate, `halogen-react`, embeds the bundle that draws the pages, with its stylesheets, fonts and icons, and the panel serves them from the binary under `/vendor/halogen-react/`;
- `halogen` embeds the panel's views and its translations;
- a plugin's crate embeds the plugin's [asset module](../extending/asset-modules.md);
- your resources, pages, dashboards and widgets are Rust types, registered in code, so there is nothing to discover or index when the server starts.

The embedded renderer needs no Node installation or asset build in your application. Build your application’s own frontend separately if it has one. A [custom theme](../extending/themes.md) or an asset module of your own also needs its documented build step.

The `halogen` crate's [Cargo features](../reference/cargo-features.md) that bring dependencies of their own are on by default. Disable features your application doesn't use to compile fewer crates. The defaults are `xlsx`, `custom-components`, `generators` and `passkeys`.

## Put the files beside it

The server needs the binary, and the directories that any Laravel for Rust application reads as it runs: `public/`, `resources/views/` and `storage/`. Nothing of Halogen's goes there. A deploy has no `vendor:publish`, no asset build for the panel and no cache command:

- The panel serves its embedded bundle even when `public/vendor/halogen-react/` holds a copy, so a stray copy can't pin an older bundle.
- The panel refuses to boot with a renderer built for another schema version than `halogen`'s, so the bundle always matches the server. `cargo update -p halogen -p halogen-react` upgrades both at once.
- Each resource builds its form and table once, as its panel boots.

Keep uploads off the server's own disk. A local `storage/` directory belongs to one server, and many hosts erase it on every deploy: [Store uploads and files](files.md) shows where they go instead.

## Set the production environment

The panel reads the variables your application sets anyway:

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

| Variable | What the panel does with it |
|---|---|
| `APP_NAME` | Names the panel unless `Panel::brand_name` gives another name. Every page's title ends with it, and the brand shows it when there is no logo. |
| `APP_ENV`, `APP_DEBUG` | Set them to `production` and `false`. The installed `AdminPolicy::view_panel` admits nobody outside `local` and `testing` until you write your own rule. With `APP_DEBUG` on, the toast of a failed write shows the error's message and the place in the code it came from. |
| `APP_KEY` | Encrypts the panel's cookies, its upload tokens and the secrets of its users' authenticator apps, and signs the application's temporary URLs. An S3 presigned URL uses the bucket's credentials instead. Changing it logs every user out, voids the uploads no save has taken, and makes each user set their authenticator app up again. |
| `APP_URL` | Builds the links of the password reset and verification emails and of the notifications of queued work. Its host is the relying party of the users' passkeys, so a panel moved to another host leaves their passkeys unusable. |
| `QUEUE_CONNECTION` | A queue that a worker runs. `halogen:doctor` reports a `sync` default queue outside `local` and `testing`. |
| `CACHE_STORE` | A store every server shares, such as `database` or `redis`, once you run more than one: the login throttle, the upload quota and the one-time links of streamed exports live there. |
| `SESSION_DOMAIN` | With [tenant domains](../panels/tenant-domains.md), the parent domain of the panel's host and the tenants' hosts, such as `.example.com`, so that a login holds on every tenant's host. |
| `BROADCAST_CONNECTION`, `REVERB_*` | Connect a panel that broadcasts to its Reverb server: [Run realtime in production](realtime.md). |
| A plugin’s required config section | A panel refuses to start while one of its plugins' sections is unset. |

[Configuration and environment](../reference/configuration.md) lists every variable and setting.

## Trust the load balancer and the hosts

Most servers sit behind a load balancer that ends HTTPS. Until the application trusts it, `request.ip()` is the load balancer's address and the URLs the panel builds start with `http://`. Name its networks, and every host the panel answers on:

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

- **Proxies.** The login's throttles count failures by address. Behind an untrusted proxy every user shares the proxy's address, and five failed logins anywhere lock everyone out for a minute. Avoid `"*"` when a request crosses more than one proxy, such as a CDN in front of the load balancer, because `"*"` then takes a proxy's address for the client's. On Laravel Cloud the framework trusts its proxy with no setting.
- **Hosts.** In production the framework answers only `APP_URL`'s host and its subdomains, and other hosts get `400 Bad Request`. List every host a panel answers on: a panel mounted with `domain("admin.example.com")` on a host of its own, and with tenant domains the parent domain and its subdomains. The list replaces the default, so it names `APP_URL`'s host too.

Serve the panel over HTTPS. The session cookie is `Secure` when `APP_URL` starts with `https`, browsers encrypt the panel's history only in a secure context, and they create and use passkeys only there.

## Deploy a release

Run the migrations and doctor with the release binary and production environment before it takes traffic:

```shell
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
```

`halogen:doctor` reads the production database with the production settings and fails the step on any problem it finds, as [Check a release with `halogen:doctor`](doctor.md) describes. Run the migrations from one server only when you run several.

Start the server from the application's directory, or set `APP_BASE_PATH` to that directory:

```shell
./halogen-shop
```

Restart every queue worker with the server. A worker runs the code it was compiled with. Pages that are open when the release starts reload on their next visit, because the panel's Inertia version is the hash of its assets, and a release that changes them changes it.

Point the load balancer's health check at the application's `/up`, which answers once the server has started. A readiness probe that should also check the database can read `GET /admin/ready`, a route the panel adds when you ask for it, as [Probe a release before it takes traffic](doctor.md#probe-a-release-before-it-takes-traffic) shows.

## Run what the panel needs beside the server

| Process | Needed when | Page |
|---|---|---|
| A queue worker, `./halogen-shop queue:work` | Password resets and verification emails, queued actions, queued and Excel exports, imports, broadcasts, discussion notifications | [Run queue workers, the scheduler and pruning](workers.md#run-a-queue-worker) |
| The scheduler, `./halogen-shop schedule:run` every minute | Always: `halogen:prune` deletes stale uploads, expired export files and old log entries | [Schedule `halogen:prune`](workers.md#schedule-halogenprune) |
| A Reverb server | A panel built with `broadcasting()` | [Run realtime in production](realtime.md) |

Run the server and the workers under a process manager, such as systemd or your container platform, so each starts with the machine and restarts when it stops.

## Serve panels on their own hosts

A panel answers under its path on `APP_URL`'s host unless [`domain`](../panels/multiple-panels.md) mounts it on a host of its own, and a panel with tenant domains answers each tenant on its tenant's host, such as `north.shop.example.com`. Two panels on two hosts may share a path, such as `/` on `admin.example.com` and on `partners.example.com`: each keeps its writes in its own activity log and broadcasts them on channels of its own, which its domain names.

The files of exports name their panel by its URL, so a release that moves a panel to another host or path leaves the download links of earlier exports answering `404`.

## Troubleshooting

### Every user is locked out of the login after a few failures

The application doesn't trust its load balancer, so every request comes from the load balancer's address and shares one throttle. Add the load balancer's networks with `trust_proxies`.

### Emails and notifications link to `http://` or to the wrong host

`APP_URL` is wrong, or the load balancer isn't trusted and the request looks like plain HTTP. Set `APP_URL` to the address users open, and trust the proxy.

### A panel's own host answers `400 Bad Request`

The host isn't among the trusted hosts. Add it, with `APP_URL`'s host, to `trust_hosts`.

### Every user was logged out after a deploy

The release changed `APP_KEY`. Keep one key per environment for its whole life; each deploy reads the same one.

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with `halogen:doctor`](doctor.md)
- How-to: [Store uploads and files](files.md)
- Concept: [Security](security.md)
