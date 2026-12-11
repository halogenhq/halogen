---
title: Production checklist
description: Verify access, runtime services, files, database and browser protections before release.
type: reference
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Review each requirement before admitting traffic and after infrastructure changes. The table identifies which checks Halogen can perform and which need operational verification.

## Access

| Check | Requirement | Verification |
|---|---|---|
| Panel membership | Supply a policy method to `Panel::new` that admits the intended team. The installed rule accepts only `local` and `testing`. | [Decide who may use a panel](../users-and-access/panel-access.md); the doctor reports `any_user` outside development. |
| Resource abilities | Define the policy methods required by each resource. | Compiler. |
| Tenant ownership | Declare each tenant resource's owner or use `without_tenant_scope` for shared records. | Boot check. |
| Debug output | Set `APP_ENV=production` and `APP_DEBUG=false`. | Inspect the release environment. |
| Encryption key | Keep a production `APP_KEY` stable across servers and deployments. | Inspect secret configuration. |

## HTTPS, proxies and hosts

| Check | Requirement | Verification |
|---|---|---|
| HTTPS | Use an HTTPS `APP_URL` for secure cookies, history encryption and passkeys. | Inspect the environment and browser. |
| History encryption | Keep the default; remove `without_history_encryption()`. | Doctor. |
| Proxy trust | Trust the load balancer's networks so throttles see client addresses and URLs use the public scheme. | Follow [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) and test through the proxy. |
| Host trust | Accept the application, panel and tenant hosts. | Requests to other hosts receive `400`. |
| Tenant sessions | Set `SESSION_DOMAIN` to the shared parent domain when tenants use subdomains. | Test login across tenant hosts. |

## Background work

| Check | Requirement | Verification |
|---|---|---|
| Queue connection | Use a worker-backed connection instead of `sync`. | Doctor outside `local` and `testing`. |
| Workers | Run `queue:work` under process management; restart workers with each release. | Process manager and queue monitoring. |
| Scheduler | Invoke `schedule:run` every minute or enable the hosting platform's scheduler. | Scheduler monitoring. |
| Pruning | Schedule `halogen:prune` hourly. | Scheduler results and error logs. |
| Durable imports | Migrate workflow tables and `imported_rows`; schedule workflow recovery and pruning. | Inspect migrations and scheduled tasks. |
| Shared state | Use a cache store that every server and the console share, which throttles, the session lock and maintenance mode read. | Check `CACHE_STORE` and connection settings; `halogen:down` refuses the `memory` and `discard` stores. |
| Sessions | Keep the session lock, and use a server-side session driver, which the lock serializes. | Check `SESSION_DRIVER`; [Run one request of a session at a time](deployment.md#run-one-request-of-a-session-at-a-time). |

## Files

| Check | Requirement | Verification |
|---|---|---|
| Privacy | Keep the panel's files disk and each export or import `file_disk` private. | Boot check; the doctor reports `allow_public_files_disk`. |
| Storage access | Permit writes and deletes on the panel's files disk. | Doctor probes both operations. |
| Durability | Give every server and worker access to the same durable files. | Inspect storage mounts or bucket configuration. |
| Bucket policy | Keep S3 buckets used for private files inaccessible to public readers. | Inspect the policy; Halogen can't read it. |

## Database

| Check | Requirement | Verification |
|---|---|---|
| Schema | Run migrations once per deployment. | Doctor reports missing resource tables and model columns. |
| Nullable fields | Match form-bound model `Option` types to column nullability. | Doctor. |
| Unique values | Back `.unique()` with a suitable unique index. | Doctor; review custom `unique_where` constraints yourself. |
| Lookups and sorts | Index relation keys and sort paths, including tenant or parent equality conditions. | Doctor. |
| Large lists | Choose indexed search and a bounded or count-free pagination mode where needed. | Doctor warns at 100,000 rows; inspect search indexes yourself. |
| Feature tables | Migrate enabled notifications, personal access tokens, saved views, activity logs and discussions. | Doctor checks those stores. |
| PostgreSQL search | Install `unaccent` and the extensions or indexes required by the selected search mode. | Inspect migrations. |
| Projection | Keep projected page records; review any `without_projection` opt-out. | Doctor. |

## The browser

| Check | Requirement | Verification |
|---|---|---|
| Content sources | Allow the origins your content needs through typed CSP directives. | Source validation at panel construction; browser reports at runtime. |
| CSP reports | Configure `report_to_panel()` or `report_to(..)` and exercise policy changes in report-only mode. | Follow [Content Security Policy](csp.md). |
| Realtime | Configure reachable Reverb credentials and run its broadcast worker. | Follow [Run realtime in production](realtime.md). Missing configuration selects polling; an unreachable configured server requires repair. |

## The release

| Check | Requirement | Verification |
|---|---|---|
| Boot in CI | Run the `panel_boots` test generated by installation. | Test result. |
| Maintenance | Run `halogen:down` before the migrations and `halogen:up` once the release passes its checks. | The panels answer `503` in between; [Hold the panels in maintenance](deployment.md#hold-the-panels-in-maintenance). |
| Database inspection | Run `./halogen-shop halogen:doctor --strict` after migrations with production settings. | Nonzero exit on findings or inspection errors. |
| Readiness | Enable `Panel::readiness_route()` for deployment probes. | `{panel}/ready` returns `204` without findings, and `503` with findings or in maintenance; inspection errors propagate. |
| Liveness | Use `/up` for frequent load-balancer checks. | Framework health response, which maintenance leaves live. |
| Audit and traces | Retain security events and export spans to your tracing system. | Follow [Trace requests and audit security](observability.md). |

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
