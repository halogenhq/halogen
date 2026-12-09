---
title: Production checklist
description: Check panel access, HTTPS, workers, storage and database settings before a release takes traffic.
type: reference
related:
  - production/deployment
  - production/doctor
  - production/security
  - reference/configuration
---

Go through this list before a panel takes real users, and again when its infrastructure changes. The **Checked by** column says what catches a miss: the compiler, the panel's boot check, `halogen:doctor`, or nothing but you.

## Access

| Item | What to set | Checked by |
|---|---|---|
| Who may enter | `Panel::new` with a policy method of your own, such as `AdminPolicy::view_panel` that admits the team; the installed one admits nobody outside `local` and `testing`. [Decide who may use a panel](../users-and-access/panel-access.md) | `halogen:doctor` reports `any_user` outside development |
| Every resource's policy | A policy method for each ability the resource asks | The compiler |
| Tenants' ownership | Each resource of a panel with tenants owned by a tenant or shared with `without_tenant_scope` | The boot check |
| Debug off | `APP_ENV=production`, `APP_DEBUG=false`, so a failed write's toast doesn't show the error and its place in the code | You |
| One key, kept | A production `APP_KEY` of its own, the same on every server and every deploy; changing it logs everyone out | You |

## HTTPS, proxies and hosts

| Item | What to set | Checked by |
|---|---|---|
| HTTPS | `APP_URL` starting with `https://`, which makes the session cookie `Secure`; browsers encrypt the panel's history and use passkeys only over HTTPS | You |
| History encryption | Leave it on: no `without_history_encryption()` | `halogen:doctor` |
| Trusted proxies | `middleware.trust_proxies([..])` with the load balancer's networks, so the login's throttles see each client's address and the panel's URLs start with `https://` | You |
| Trusted hosts | `middleware.trust_hosts([..])` with every host a panel answers on: its own `domain(..)`, and the tenants' parent domain and subdomains | You; the framework answers `400` to other hosts |
| Tenant domains' session | `SESSION_DOMAIN` set to the tenants' parent domain, such as `.example.com` | You |

[Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) shows the middleware.

## Background work

| Item | What to set | Checked by |
|---|---|---|
| A queue | `QUEUE_CONNECTION` other than `sync`, such as `database` | `halogen:doctor` outside development |
| A queue worker | `queue:work` under a process manager, restarted on every deploy | You |
| The scheduler | `schedule:run` every minute, or Laravel Cloud's scheduler | You |
| `halogen:prune` | Scheduled hourly, so stale uploads, expired exports and old log entries go | You |
| Imports' tables | The workflow tables and `imported_rows`, and `workflow:recover` and `workflow:prune` scheduled | You |
| A shared cache | `CACHE_STORE` that every server shares, such as `database`, once you run more than one | You |

[Run queue workers, the scheduler and pruning](workers.md) covers each.

## Files

| Item | What to set | Checked by |
|---|---|---|
| A private files disk | The default disk or `Panel::files_disk(..)` private, and each export's and import's `file_disk(..)` | The boot check refuses a public one; `halogen:doctor` reports `allow_public_files_disk` |
| A writable files disk | Credentials and permissions that let the panel write | `halogen:doctor` writes a file and deletes it |
| Shared storage | Durable storage reachable by the server and every worker, such as a private bucket | You |
| Private buckets | An S3 bucket's policy keeps the panel's files private; the panel can't read it | You |

[Store uploads and files](files.md) covers each.

## Database

| Item | What to set | Checked by |
|---|---|---|
| Migrations | `migrate --force` on every deploy, from one server | `halogen:doctor` reports a missing table or column |
| Nullability | Form-bound model fields agree with their columns: `Option` for nullable columns | `halogen:doctor` |
| Unique indexes | A unique index for each `.unique()` field | `halogen:doctor` |
| Indexes for lists | An index for each relation's key and each sorted column | `halogen:doctor` |
| Large tables | Indexed search and a bounded count or count-free pagination from 100,000 rows on | `halogen:doctor` warns about searchable columns and default pagination; inspect search indexes yourself |
| The panel's tables | The tables of notifications, saved views, the activity log and discussions, for each that the panel turns on | `halogen:doctor` |
| `unaccent` | The extension on PostgreSQL, for searches that ignore accents | You |
| Projection | No `without_projection()` on a model that holds secrets | `halogen:doctor` |

[Check a release with `halogen:doctor`](doctor.md) shows each message and its fix; [Databases](databases.md) covers each engine.

## The browser

| Item | What to set | Checked by |
|---|---|---|
| Content Security Policy | `Directive` sources for what your content loads from other origins, such as a CDN | `add` panics on an unsafe source; the browser reports the rest |
| Violation reports | `report_to_panel()` or `report_to(..)`; test policy changes in report-only mode | You |
| Reverb | `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables of a managed server, for a panel that broadcasts | You; a missing connection selects polling, but an unreachable configured server needs repair |

[Content Security Policy](csp.md) and [Run realtime in production](realtime.md) cover each.

## The release

| Item | What to set | Checked by |
|---|---|---|
| The boot check in CI | The `panel_boots` test that `halogen:install` writes, under `cargo test` | The boot check, before the deploy |
| The doctor in the deploy | `./halogen-shop halogen:doctor --strict` after the migrations, with the production environment | Fails the step on any problem |
| A readiness probe | `Panel::readiness_route()`, and the probe pointed at `{panel}/ready` | `503` for reported findings; inspection errors can fail the request |
| Health checks | The load balancer's health check on `/up` | The framework |
| A trail | A listener for the security events you alert on, and spans exported to your tracing tool | You |

[Trace requests and audit security](observability.md) covers the last row.

## See also

- How-to: [Deploy a panel](deployment.md)
- How-to: [Check a release with `halogen:doctor`](doctor.md)
- Concept: [Security](security.md)
- Reference: [Configuration and environment](../reference/configuration.md)
