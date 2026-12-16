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

Review each requirement before a release takes traffic and after a change to the infrastructure. Each row says whether Halogen checks it or you verify it yourself.

## Access

| Check | Requirement | Verification |
|---|---|---|
| Panel membership | Give `Panel::new` a policy method that admits the intended team. The installed rule accepts only `local` and `testing`. | [Decide who may use a panel](../users-and-access/panel-access.md); the doctor reports `any_user` outside development. |
| Resource abilities | Define the policy methods that each resource needs. | Compiler. |
| Tenant ownership | Declare each tenant resource's owner, or use `without_tenant_scope` for shared records. | Boot check. |
| Debug output | Set `APP_ENV=production` and `APP_DEBUG=false`. | Inspect the release's environment. |
| Encryption key | Keep a production `APP_KEY` the same across servers and deployments. | Inspect the secrets' configuration. |

## HTTPS, proxies and hosts

| Check | Requirement | Verification |
|---|---|---|
| HTTPS | Use an HTTPS `APP_URL`, for secure cookies, history encryption and passkeys. | Inspect the environment and the browser. |
| History encryption | Keep the default, without `without_history_encryption()`. | Doctor. |
| Proxy trust | Trust the load balancer's networks, so throttles see the clients' addresses and URLs use the public scheme. | Follow [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) and test through the proxy. |
| Host trust | Accept the application's, the panels' and the tenants' hosts. | A request to another host answers `400`. |
| Tenant sessions | Set `SESSION_DOMAIN` to the shared parent domain when tenants use subdomains. | Test a login across the tenants' hosts. |

## Background work

| Check | Requirement | Verification |
|---|---|---|
| Queue connection | Use a connection that workers read, not `sync`. | Doctor outside `local` and `testing`. |
| Workers | Run `queue:work` under a process manager, and restart the workers on each release. | The process manager and the queue's monitoring. |
| Scheduler | Run `schedule:run` every minute, or turn on the hosting platform's scheduler. | The scheduler's monitoring. |
| Pruning | Schedule `halogen:prune` hourly. | The scheduler's results and the error logs. |
| Durable imports | Run the migrations that `halogen:install --imports` writes, for the workflow tables and `imported_rows`, beside the job batch tables, and schedule the workflows' recovery and pruning. | The doctor reports a missing `imported_rows` table, and a missing workflow table when the workflows run in the database; inspect the scheduled tasks. |
| Shared state | Use a cache store that every server and the console share, which throttles, the session lock and maintenance read. | Check `CACHE_STORE` and its connection; `halogen:down` refuses the `memory` and `discard` stores. |
| Sessions | Keep the session lock, and use a server-side session driver, whose writes the lock puts in order. | Check `SESSION_DRIVER`; [Run one write of a session at a time](deployment.md#run-one-write-of-a-session-at-a-time). |
| Idle sessions | Set how long the panel stays open on a screen that nobody uses. Neither a list that polls nor typing in a form [extends the session](deployment.md#run-one-write-of-a-session-at-a-time), and an unsaved form waits for its user to log in again. | Check `SESSION_LIFETIME`, 120 minutes unless set. |

## Files

| Check | Requirement | Verification |
|---|---|---|
| Privacy | Keep the panel's files disk and each export's or import's `file_disk` private. | Boot check; the doctor reports `allow_public_files_disk`. |
| Storage access | Allow writes and deletes on the panel's files disk. | The doctor tries both. |
| Durability | Give every server and worker the same durable files. | Inspect the storage's mounts or the bucket's configuration. |
| Bucket policy | Keep an S3 bucket of private files closed to public readers. | Inspect the policy; Halogen can't read it. |

## Database

| Check | Requirement | Verification |
|---|---|---|
| Schema | Run the migrations once for each deployment. | The doctor reports missing resource tables and model columns. |
| Nullable fields | Match each `Option` of a model's field that a form binds to its column's nullability. | Doctor. |
| Unique values | Back `.unique()` with a unique index that fits it. | Doctor; review a custom `unique_where` yourself. |
| Lookups and sorts | Index the relations' keys and the sorts' paths, with the tenant's or the parent's equality columns. | Doctor. |
| Large lists | Choose an indexed search, and a pagination with a bounded count or none, where a list needs it. | The doctor warns from 100,000 rows; inspect the search's indexes yourself. |
| Feature tables | Migrate the tables of the features you enable: notifications, personal access tokens, saved views, the activity log, discussions, and the imports' workflow and `imported_rows` tables. | The doctor checks each of them. |
| PostgreSQL search | Install `unaccent` and the extensions or indexes that the chosen search mode needs. | Inspect the migrations. |
| Projection | Keep the pages' records projected, and review any `without_projection`. | Doctor. |

## The browser

| Check | Requirement | Verification |
|---|---|---|
| Content sources | Allow the origins your content needs with `content_security_policy(Directive::.., [..])`. | The sources are validated as the panel builds; the browser reports at run time. |
| CSP reports | Send the violations somewhere with `content_security_policy_report_to_panel()` or `content_security_policy_report_to(url)`, and try a change of the policy under `content_security_policy_report_only()`. | Follow [Content Security Policy](csp.md). |
| Realtime | Configure reachable Reverb credentials and run its broadcast worker. | Follow [Run realtime in production](realtime.md). Without a configuration the panel polls; a configured server that can't be reached needs repair. |
| Server rendering | For a panel with `ssr()`, set `INERTIA_SSR=true`, run `halogen:ssr` with each release and restart its Node process, whose port stays off the network. | The doctor reports files of another build. Follow [Render pages on the server](server-rendering.md). |

## The release

| Check | Requirement | Verification |
|---|---|---|
| Boot in CI | Run the `panel_boots` test that the installer generates. | The test's result. |
| Maintenance | Run `halogen:down` before the migrations and `halogen:up` once the release passes its checks. | The panels answer `503` in between; [Hold the panels in maintenance](deployment.md#hold-the-panels-in-maintenance). |
| Database inspection | Run `./halogen-shop halogen:doctor --strict` after the migrations, with the production settings. | A nonzero exit on a finding or an error while inspecting. |
| Readiness | Enable `Panel::readiness_route()` for the deployment's probes. | `{panel}/ready` answers `204` without findings, and `503` with findings or in maintenance; an error while inspecting propagates. |
| Liveness | Use `/up` for the load balancer's frequent checks. | The framework's health response, which maintenance leaves live. |
| Audit and traces | Keep the security events and export the spans to your tracing system. | Follow [Trace requests and audit security](observability.md). |

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
