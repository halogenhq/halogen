---
title: Deploy a panel
description: Package the application, configure production sessions and hosts, and check a release before admitting traffic.
type: how-to
related:
  - test-and-deploy/security
  - test-and-deploy/doctor
  - test-and-deploy/workers
  - test-and-deploy/performance
  - panels/realtime
---

:::rust
Build your own theme and asset modules first. `halogen-react` embeds the renderer, so a panel needs Node at runtime only for [server rendering](performance.md#server-rendering).

```sh
cargo build --release --locked
```

Deploy `target/release/halogen-shop` with your public files, runtime views and writable storage. Run it from the application directory or set `APP_BASE_PATH`. Follow the [Laravel Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment) for process supervision.
:::

:::go
Build any theme or asset modules your application embeds before compiling. `halogenhq.dev/halogen/react` ships the renderer. Only [server rendering](performance.md#server-rendering) needs a Node process.

```sh
go build -o shop .
```

Deploy `shop` and any public files it serves. Provide writable storage. Start it in the application directory or set `APP_BASE_PATH`. See [Laravel Go deployment](https://laravel.com/go/docs/0.x/deployment) for the target platform.
:::

## Set the production environment

:::rust
Set `APP_NAME` for the default brand or override it with `Panel::brand_name`. Set `APP_URL` to the public HTTPS origin for email and notification links. Supply `DATABASE_URL`, plugin configuration and the same `APP_KEY` on every instance. Keep earlier keys in `APP_PREVIOUS_KEYS` during rotation.

Add `trust_proxies` and `trust_hosts` to the application's `with_middleware` closure. Replace the proxy range with the networks terminating TLS. Include every panel and tenant host. Unlisted hosts receive `400`. For a dedicated host, set `Panel::domain` and mount at `/`.
:::

:::go
Set `APP_NAME` or override it with `BrandName`. Use the public HTTPS origin as `APP_URL`. Provide `DATABASE_URL` and the settings each plugin reads during installation. Share `APP_KEY` across instances and releases. Keep earlier keys in `APP_PREVIOUS_KEYS` during rotation.

Configure `Middleware` in `bootstrap/app.go`. Set `Proxies` to the actual load balancer networks so throttles see the client address. Include every application, panel and tenant host in `TrustHosts`. Unlisted hosts receive `400`. A dedicated panel can use `Panel.Domain` with path `/`.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/src/deployment.rs#test-and-deploy/deployment/3]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/deployment/bootstrap/app.go#test-and-deploy/deployment/3]{meta='title="bootstrap/app.go"'}

## Run one write of a session at a time

:::rust
Choose shared stores such as `database` for `SESSION_DRIVER` and `CACHE_STORE`. Set `SESSION_LIFETIME` in minutes. Set `SESSION_DOMAIN` to a common parent only when subdomains share a login.

With a server-side session, `session_lock` sets the maximum hold time and `session_lock_wait` the wait. Each defaults to ten seconds. Hold for at least one second. A zero wait refuses contention immediately with `423` and `Retry-After: 1`. A write that outlasts its lock can overlap the next one. `without_session_lock` lets concurrent writes overwrite each other's changes.

Visits, searches and saves extend the session. Polls and deferred loads leave it idle. After expiry, sign in again and select pending files again.
:::

:::go
Use a shared `CACHE_STORE` and a server-side `SESSION_DRIVER`, such as `database` or `redis`. Cookie sessions take no lock. Set `SESSION_LIFETIME` in minutes and use `SESSION_DOMAIN` for a login shared across trusted subdomains.

`SessionLock` sets the maximum hold time, at least one second. `SessionLockWait` sets the wait. Both default to ten seconds. Zero wait returns `423` with `Retry-After: 1` immediately on contention. A request that outlasts the lock can overlap another write. `WithoutSessionLock` risks losing a logout or toast.

Visits, searches and saves renew the session. Polls and deferred loads don't. After signing in again, reselect pending files.
:::

## Hold the panels in maintenance

:::rust
Pause all panels through the shared cache. The command refuses `memory` and `discard`. Use the same store for the web and console processes. `--retry` sets `Retry-After` in seconds and `--refresh` sets the browser reload interval. Use `--with-secret` to generate a bypass URL or `--secret` to supply letters, digits, `-` or `_`. Keep that URL private.

```sh
./halogen-shop halogen:down --retry=60 --refresh=15
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
```

Panel requests receive `503` while `/up` stays live. Fix findings before running `./halogen-shop halogen:up`.
:::

:::go
Drain the old instances at the load balancer. Serve the platform's maintenance page while you migrate once and inspect the release.

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Keep the release out of rotation until you resolve the findings and the readiness probe passes.
:::

## Production checklist [#checklist]

:::rust
- Set `APP_ENV=production`, `APP_DEBUG=false` and `SESSION_SECURE_COOKIE=true`. Replace the installer's local access rule. Check role and tenant restrictions with [smoke tests](set-up-tests.md#smoke-tests).
- Verify the database backup, private storage, monitoring and indexes. Review the [content security policy](security.md#csp). Configure `BROADCAST_CONNECTION` and `REVERB_*` for [live updates](../panels/realtime.md).
- Set `QUEUE_CONNECTION` to the connection your [workers](workers.md) consume. Restart the web process and workers. On Laravel Cloud, enable the scheduler, use durable buckets and enable the `sqs` feature for managed queues or `redis` for Valkey.
- Check `/up` for liveness and [`{panel}/ready`](doctor.md#probe-a-release-before-it-takes-traffic) for readiness before routing traffic.
:::

:::go
- Set `APP_ENV=production`, `APP_DEBUG=false` and `SESSION_SECURE_COOKIE=true`. Supply a production admission rule. Run [smoke tests](set-up-tests.md#smoke-tests) for each role and check tenant isolation.
- Verify the database backup, private storage, monitoring and indexes. Review the [content security policy](security.md#csp). Supply `BROADCAST_CONNECTION` and `REVERB_*` for [live updates](../panels/realtime.md).
- Set `QUEUE_CONNECTION` for your [workers](workers.md). Restart them with the server. On Laravel Cloud, use shared buckets, enable the scheduler and choose a managed queue (`cloud`) or a supervised worker.
- Check `/up` for liveness. Enable [`ReadinessRoute`](doctor.md#probe-a-release-before-it-takes-traffic) and wait for `204` before sending traffic.
:::
