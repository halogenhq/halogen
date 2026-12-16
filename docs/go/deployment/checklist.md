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
| Panel membership | Give `halogen.NewPanel` an ability that admits the intended team. The rule that `halogen:install` writes admits only in `local` and `testing`. | [Decide who may use a panel](../users-and-access/panel-access.md). |
| Resource abilities | Set the policy's abilities that each resource's pages need. | Boot check. |
| Tenant ownership | Declare each tenant resource's owner, or use `WithoutTenantScope` for shared records. | Boot check. |
| Debug output | Set `APP_ENV=production` and `APP_DEBUG=false`. | Inspect the release's environment. |
| Encryption key | Keep a production `APP_KEY` the same across servers and deployments. | Inspect the secrets' configuration. |

## HTTPS, proxies and hosts

| Check | Requirement | Verification |
|---|---|---|
| HTTPS | Use an HTTPS `APP_URL`, for secure cookies, history encryption and passkeys. | Inspect the environment and the browser. |
| History encryption | Keep the default, without `WithoutHistoryEncryption`. | Doctor. |
| Proxy trust | Trust the load balancer's networks, so throttles see the clients' addresses and URLs use the public scheme. | Follow [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) and test through the proxy. |
| Host trust | Accept the application's, the panels' and the tenants' hosts. | A request to another host answers `400`. |
| Tenant sessions | Set `SESSION_DOMAIN` to the shared parent domain when tenants use subdomains. | Test a login across the tenants' hosts. |

## Background work

| Check | Requirement | Verification |
|---|---|---|
| Queue connection | Use a connection that workers read, not `sync`. | Doctor outside `local` and `testing`. |
| Workers | Run `queue:work` under a process manager, and restart the workers on each release. | The process manager and the queue's monitoring. |
| Scheduler | Run `schedule:work`, or `schedule:run` every minute, or turn on the hosting platform's scheduler. | The scheduler's monitoring. |
| Pruning | Let the panel's hourly prune run on the schedule, or run `halogen:prune`. | The scheduler's results and the error logs. |
| Durable imports | Run the migrations that `halogen:install --imports` writes, for the workflow tables and `imported_rows`. | The doctor reports a missing `imported_rows` table, and a missing workflow table when the workflows run in the database. |
| Shared state | Use a cache store that every server and the console share, which the throttles and the session lock read. | Check `CACHE_STORE`, `memory` unless set, and its connection. |
| Sessions | Keep the session lock, and use a server-side session driver, whose writes the lock puts in order. | Check `SESSION_DRIVER`, `cookie` unless set; [Run one write of a session at a time](deployment.md#run-one-write-of-a-session-at-a-time). |
| Idle sessions | Set how long the panel stays open on a screen that nobody uses. Neither a list that polls nor typing in a form [extends the session](deployment.md#run-one-write-of-a-session-at-a-time), and an unsaved form waits for its user to log in again. | Check `SESSION_LIFETIME`, 120 minutes unless set. |

## Files

| Check | Requirement | Verification |
|---|---|---|
| Privacy | Keep the panel's files disk and each export's or import's `FileDisk` private. | Boot check; the doctor reports `AllowPublicFilesDisk`. |
| Storage access | Allow writes and deletes on the panel's files disk. | The doctor tries both. |
| Durability | Give every server and worker the same durable files. | Inspect the storage's mounts or the bucket's configuration. |
| Bucket policy | Keep an S3 bucket of private files closed to public readers. | Inspect the policy; Halogen can't read it. |

## Database

| Check | Requirement | Verification |
|---|---|---|
| Schema | Run the migrations once for each deployment. | The doctor reports missing resource tables and model columns. |
| Nullable fields | Match each pointer field of a model that a form binds to its column's nullability. | Doctor. |
| Unique values | Back `Unique` with a unique index that fits it. | Doctor; review a custom `UniqueWhere` yourself. |
| Lookups and sorts | Index the relations' keys and the sorts' columns, with the tenant's equality column. | Doctor. |
| Large lists | Choose an indexed search, and a pagination with a bounded count or none, where a list needs it. | The doctor warns from 100,000 rows; inspect the search's indexes yourself. |
| Feature tables | Migrate the tables of the features you enable: notifications, saved views, the activity log, discussions, collaborative drafts, and the imports' workflow and `imported_rows` tables. | The doctor checks the notifications', the saved views', the activity log's, the discussions' and the imports' tables. |
| PostgreSQL search | Install `unaccent` and the extensions or indexes that the chosen search mode needs. | Inspect the migrations. |
| Projection | Keep the pages' records projected, and review any `WithoutProjection`. | Doctor. |

## The browser

| Check | Requirement | Verification |
|---|---|---|
| Content sources | Allow the origins your content needs with `ContentSecurityPolicy` and a `halogen.Directive` constant. | The sources are validated as the panel boots; the browser reports at run time. |
| CSP reports | Send the violations somewhere with `ContentSecurityPolicyReportToPanel` or `ContentSecurityPolicyReportTo`, and try a change of the policy under `ContentSecurityPolicyReportOnly`. | Follow [Configure Content Security Policy](csp.md). |
| Realtime | Configure reachable Reverb credentials and run its broadcast worker. | Follow [Run realtime in production](realtime.md). Without a configuration the panel polls; a configured server that can't be reached needs repair. |
| Server rendering | For a panel that calls `SSR`, set `INERTIA_SSR=true`, run `halogen:ssr` with each release and restart its Node process, whose port stays off the public network. | The doctor reports files of another build. Follow [Render pages on the server](server-rendering.md). |

## The release

| Check | Requirement | Verification |
|---|---|---|
| Boot in CI | Run the `TestThePanelBoots` test that `halogen:install` writes, with `halogentest.AssertPanelBoots`. | The test's result. |
| Maintenance | Hold traffic at the load balancer or the platform while the migrations run, and admit it once the release passes its checks. | [Hold the panels in maintenance](deployment.md#hold-the-panels-in-maintenance). |
| Database inspection | Run `./shop halogen:doctor --strict` after the migrations, with the production settings. | A nonzero exit on a finding or an error while inspecting. |
| Readiness | Turn on the panel's `ReadinessRoute` for the deployment's probes. | `{panel}/ready` answers `204` without findings, and `503` with findings; an error while inspecting propagates. |
| Liveness | Use the application's health route, `/up`, for the load balancer's frequent checks. | The framework's health response. |
| Audit and traces | Keep the security events and export the spans to your tracing system. | Follow [Trace requests and audit security](observability.md). |

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Explanation: [Testing a panel](../testing/index.md)
