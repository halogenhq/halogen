---
title: Production checklist
description: Check a panel with the production configuration and verify the proxy, browser, workers and storage before admitting traffic.
type: reference
related:
  - deployment/doctor
  - deployment/deployment
  - deployment/workers
  - deployment/files
  - reference/configuration
prerequisites:
  - panels/configuration
---

After migrating, run `./halogen-shop halogen:doctor --strict` with the release's [environment](../../reference/configuration.md). A finding or an inspection error gives a nonzero exit. The [doctor](doctor.md) checks the application it runs in. Use the checks below to verify what happens beyond that process.

## Access

| Check | How to verify it |
|---|---|
| Panel entry | Replace the installer's development rule with [your admission policy](../../users-and-access/index.md#panel-access). Test an admitted user and a denied user. The doctor flags `any_user` outside development. |
| Resource access | The compiler checks required policy methods. Test a denied write as well as a permitted one. |
| Tenant ownership | At boot, each tenant resource needs an owner or an explicit `without_tenant_scope` for shared records. Try a record from another tenant. |
| Error details | Inspect the deployed settings for `APP_ENV=production` and `APP_DEBUG=false`. |
| Encryption | Check that every server and worker uses the same stable `APP_KEY` across releases. |

## HTTPS, proxies and hosts

| Check | How to verify it |
|---|---|
| Public origin | Set `APP_URL` to the public HTTPS origin. Follow a password reset link through the deployed proxy and check the host and scheme. |
| Secure cookies | Set `SESSION_SECURE_COOKIE=true` and inspect the session cookie's `Secure` flag after login. [Laravel Rust](https://laravel.com/rust/docs/0.x/session) otherwise derives it from the scheme of `APP_URL`. |
| Trusted proxies | Set `trust_proxies` to the [load balancer networks](deployment.md#trust-the-load-balancer-and-the-hosts). Check that throttling sees the client address and Laravel sees HTTPS. |
| Trusted hosts | Use `trust_hosts` to configure `TrustHosts` for the application, panel and tenant hosts. A request reaching the application with an unlisted host should return `400`. |
| Tenant cookies | If tenants share a login across subdomains, set `SESSION_DOMAIN` to their common parent and test switching hosts. |
| Browser history | Keep history encryption enabled. The doctor flags `without_history_encryption`. |

## Background work

| Check | How to verify it |
|---|---|
| Queue | Set `QUEUE_CONNECTION` to a connection the workers consume. The doctor reports `sync` outside `local` and `testing`. |
| Workers | Supervise `queue:work` and restart workers on deploy. Dispatch a job to each queue and confirm a worker finishes it. |
| Scheduler | Run `schedule:run` every minute or supervise `schedule:work`. Check the last successful tick. |
| Pruning | Register `halogen:prune` hourly. Check the [scheduled tasks](workers.md#schedule-halogenprune) and logs for failures. |
| Imports | Migrate the batch and workflow tables and `imported_rows`. Check workflow recovery and pruning. The doctor checks receipts and the database workflow store when used. |
| Shared cache | Set `CACHE_STORE` to a store the console and every server share. Check that throttles and locks work across instances. `halogen:down` refuses `memory` and `discard`. |
| Session writes | Keep the [session lock](deployment.md#run-one-write-of-a-session-at-a-time). Choose a server-side `SESSION_DRIVER`. The doctor flags `cookie` outside development. |
| Idle timeout | Set `SESSION_LIFETIME` in minutes, 120 by default. Leave a polling list open and verify that the session expires. |

## Files

| Check | How to verify it |
|---|---|
| Private working files | Choose a private panel disk and keep each import and export's `file_disk` private. Boot checks the selection. The doctor reports `allow_public_files_disk`. |
| Permissions | The doctor writes and deletes a probe file. Check the worker's credentials separately if they differ. |
| Shared storage | Open a [file](files.md) produced by a worker from another server. Confirm that it survives deployment. |
| Public access | Inspect the bucket policy and try an anonymous download of a private test file. The doctor can't inspect bucket policies. |

## Database

| Check | How to verify it |
|---|---|
| Migrations | Migrate once per release. The doctor checks resource tables, model columns and the nullability of form fields bound to `Option` values. |
| Feature tables | Apply migrations for enabled features, including notifications, saved views, activity, discussions, collaboration, imports and client access. Review the doctor's store findings. |
| Unique rules | Back `unique` with a matching unique index. The doctor checks the index. Review custom `unique_where` conditions yourself. |
| Relationships and sorting | Review the doctor's index findings, including equality columns for scoped queries. |
| Large lists | At 100,000 rows, review the doctor's warnings, query plans, search indexes and pagination counts. |
| PostgreSQL | Verify that migrations install `unaccent` and any other extensions your search mode uses. |
| Record data | The doctor flags `without_projection`. Review which attributes reach the browser. |

## The browser

| Check | How to verify it |
|---|---|
| Content sources | Allow required origins with `content_security_policy`. Boot validates sources. Inspect browser violations on the deployed pages. |
| Reports | Test [CSP](csp.md) changes in report-only mode, verify delivery to your reporting endpoint and enable enforcement. |
| Realtime | Verify [Reverb](../../panels/realtime.md#production) from a browser and confirm that a broadcast worker delivers an update. |
| Server rendering | For `ssr`, set `INERTIA_SSR=true`, run `halogen:ssr` per release and restart the [Node process](server-rendering.md) on a private port. The doctor detects stale files. |

## The release

1. Run the generated `panel_boots` test in CI.
2. [Hold traffic](deployment.md#hold-the-panels-in-maintenance) with `halogen:down` while you migrate. Run `./halogen-shop halogen:doctor --strict` and resolve the findings.
3. Use `/up` for frequent liveness checks. Run `halogen:up` after inspection. With `Panel::readiness_route` enabled, request `{panel}/ready`. Expect `204` on a clean inspection and `503` on findings or during maintenance. Inspection errors propagate.
4. Admit traffic and check [security events and traces](observability.md) for a sign-in and a resource visit.

## See also

- [Deploy a panel](deployment.md) gives the release commands.
- [Run workers, scheduling and pruning](workers.md) covers process setup.
- [Smoke-test every resource](../testing/smoke-tests.md) checks registered pages.
- [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety) explains when each check runs.
