---
title: "HTTP routes and endpoint behavior"
description: Panel route families, HTTP methods, response modes, authorization gates and request limits.
type: reference
related:
  - shared/query
  - shared/flash-and-errors
  - shared/http-api
  - shared/mcp-tools
---

Panel routes start at the panel path, `/admin` in Shop. A feature's routes exist when the panel enables that feature. A tenant or a cluster can add path segments.

`{resource}` is a resource slug, `{key}` its record's route key, `{page}` a page slug and `{action}` an action ID. URL segments follow the [identifier rules](schema.md#identifiers). Encode each route-key segment rather than concatenating unescaped values.

## Responses and gates

A browser GET returns HTML on the first visit and Inertia page JSON on later visits. Browser writes generally redirect to an Inertia page, carrying flash data or validation errors. JSON endpoints return their own contract definitions.

The browser stack supplies encrypted cookies, the session, the locale, the appearance, Inertia props and CSRF checks. Authentication, panel access, email verification, second-factor setup and password confirmation gates apply where required. Tenant routes add tenant identification, membership and subscription checks. Precognition validates writes without running them.

A denied operation can return `403`; a missing or out-of-scope record returns `404`. Invalid JSON input returns `422`, and throttling `429`. A stale browser save redirects with a conflict flash. [Flash and errors](flash-and-errors.md) tells these apart from the bearer API's preconditions.

## Assets and probes

| Method | Path | Response |
|---|---|---|
| GET | `/vendor/halogen-{renderer}/{path}` | Compressed renderer assets |
| POST | `{panel}/csp-reports` | CSP report ingestion, when enabled |
| GET | `{panel}/ready` | `204` when ready, `503` when checks fail |
| GET | `{panel}/manifest.webmanifest` | Manifest when enabled, otherwise `404` |

Assets, reports and readiness probes don't start a session. The manifest uses the browser stack.

## Login and accounts

The authentication slugs below are defaults, which configured slugs replace.

| Method | Path | Result |
|---|---|---|
| GET, POST | `{panel}/login` | Login form and submission |
| GET, POST | `{panel}/forgot-password` | Password-reset request |
| GET | `{panel}/reset-password/{token}` | Reset form |
| POST | `{panel}/reset-password` | Reset submission |
| GET, POST | `{panel}/register` | Registration |
| GET | `{panel}/auth/{provider}/redirect`, `…/callback` | Social sign-in |
| POST | `{panel}/logout` | End session |
| GET, POST | `{panel}/verify-email` | Verification prompt or resend |
| GET | `{panel}/email-change/verify`, `…/revert` | Confirm or revert email change |
| PUT | `{panel}/password` | Profile password change |
| GET | `{panel}/impersonation/{user}` | Signed impersonation start |
| DELETE | `{panel}/impersonation` | Stop impersonation |
| GET, POST | `{panel}/confirm-password` | Password or second-factor confirmation |
| POST | `{panel}/confirm-password/codes` | Send confirmation code |
| POST | `{panel}/access-tokens` | Create personal credential, reveal secret once |
| DELETE | `{panel}/access-tokens/{id}`, `{panel}/ai-clients/{id}` | Revoke own credential or client |

Administrative revocation also uses `{panel}/{resource}/{key}/access-tokens/{id}` and `…/ai-clients/{id}`, with the corresponding authorization.

## Second factors

All paths in this table begin with `{panel}/multi-factor-authentication`. `{provider}` is the ID of a provider of the application's or a plugin's own.

| Method | Suffix | Result |
|---|---|---|
| GET, POST | `/challenge` | Login challenge and answer |
| POST | `/challenge/codes` | Send sign-in code |
| GET | `/set-up` | Required setup page |
| GET | `/app/create` | Prepare authenticator secret |
| POST, DELETE | `/app` | Enable or remove authenticator |
| POST | `/app/recovery-codes` | Replace recovery codes |
| POST, DELETE | `/email` | Enable or remove email factor |
| POST | `/email/codes` | Send setup code |
| GET | `/passkeys/create` | Prepare registration |
| POST | `/passkeys` | Register passkey |
| DELETE | `/passkeys/{id}` | Remove passkey |
| POST | `/{provider}/actions/{action}` | Run a provider's management action, such as its setup |

A provider's management action runs for the logged-in user with its modal's input as the JSON body. An unknown provider or action returns `404`, a denied one `403` and invalid input `422`.

## Panel and page routes

| Method | Path | Result |
|---|---|---|
| GET | `{panel}` | Home dashboard |
| GET | `{panel}/{dashboard}` | Additional dashboard |
| GET | `{panel}/activity` | Activity page |
| GET | `{panel}/global-search?search=…` | Authorized result groups: each resource's, then each search provider's |
| POST | `{panel}/uploads` | Upload token |
| DELETE | `{panel}/queued-runs/{id}` | Cancel queued run |
| POST | `{panel}/user-menu/actions/{action}` | User-menu operation |
| PATCH, DELETE | `{panel}/database-notifications`, `…/{id}` | Mark read or remove notifications |
| POST | `{panel}/broadcasting/auth` | Private-channel authorization |
| GET | `{panel}/{page}` | Schema or custom page |
| PATCH | `{panel}/{page}` | Schema-page submit |
| POST | `{panel}/{page}/actions/{action}` | Header action |
| POST | `{panel}/{page}/form-actions/{action}` | Form action |
| POST | `{panel}/{page}/{handler}` | Declared custom-page handler |
| GET | `{panel}/{dashboard}/fields/{field}/options` | Dashboard relationship options |
| GET | `{panel}/{cluster}` | Redirect to first cluster member |

The home dashboard's actions and options use `{panel}/actions/{action}` and `{panel}/fields/{field}/options`.

## Resources

| Method | Suffix after `{panel}/{resource}` | Result |
|---|---|---|
| GET | Empty | List page |
| GET | `/create` | Create page |
| POST | Empty | Store record |
| GET | `/{key}` | View page |
| GET | `/{key}/edit` | Edit page |
| PATCH | `/{key}` | Update record |
| PATCH | `/{key}/columns/{column}` | Editable-cell save |
| POST | `/{key}/actions/{action}` | Record action, including built-in delete |
| POST | `/actions/{action}` | Resource action |
| POST | `/bulk-actions/{action}` | Selected-record action |
| POST, DELETE | `/undo/{id}` | Execute or release undo |
| POST | `/form-state` | Live field-state round trip |
| POST | `/form-actions/{action}` | Unsaved form operation |
| GET | `/fields/{field}/options` | Relationship options |
| GET, POST | `/fields/{field}/option-form` | Option create form and save |
| GET, PATCH | `/fields/{field}/option-form/{key}` | Option edit form and save |
| GET | `/fields/{field}/mentions` | Editor mention candidates |
| GET, POST | `/fields/{field}/blocks/{block}` | Block form and submitted preview |
| POST | `/fields/{field}/blocks/{block}/preview` | Stored block preview |
| GET | `/filters/{filter}/options` | Filter options |
| POST | `/exports` | Start export |
| GET | `/exports/{file}`, `/exports/streams/{token}` | Queued file, or signed stream of a streamed format |
| POST | `/imports` | Start import |
| GET | `/imports/example`, `/imports/{import}/failures` | Example CSV or failed rows |
| GET | `/action-downloads/{token}` | Signed action download |
| POST | `/saved-views` | Create saved view |
| PATCH, DELETE | `/saved-views/{id}` | Change or remove owned view |
| GET, POST | `/{key}/fields/{field}/collaboration` | Synchronize collaborative draft |

Deletion through the browser is an action POST. The bearer API's DELETE operation is a separate protocol. An export's file carries the media type of the format that wrote it.

## Relations and nested records

Under `{panel}/{resource}/{key}/relations/{relation}`, POST creates a related record; GET and PATCH on `/{related}` load or save one. Row actions use `/{related}/actions/{action}`, bulk actions `/bulk-actions/{action}` and attach or associate actions `/actions/{action}`. Select options use `/fields/{field}/options` or `/actions/{action}/fields/{field}/options`.

Record pages and relation pages use `{panel}/{resource}/{key}/{page}`. A nested resource's list and store use that same parent prefix, and every route of a resource of its own follows beneath it: `/create`, `/{record}`, `/{record}/edit`, `/{record}/actions/{action}`, `/{record}/columns/{column}`, `/bulk-actions/{action}`, `/exports`, `/imports`, `/saved-views`, `/form-state`, `/form-actions/{name}` and the select options. The parent record is checked within its resource's scope before a child record is exposed, and the nested resource's slug alone, without a parent record, answers `404`.

## Discussions

A record or page context adds `/discussion`: GET reads and POST creates a message. `/discussion/mentions` searches mention candidates; PATCH or DELETE `/discussion/{message}` edits or deletes one. Returned messages and allowed operations reflect the viewer's policy.

## Tenants and clusters

Tenant pages and resources sit under `{panel}/{tenant}` unless tenant-domain routing supplies the context. Tenant-menu actions use `/tenant-menu/actions/{action}`, and billing uses the configured billing slug. Login and tenant registration stay outside tenant scope; account routes also have tenant-path registrations.

Clusters prefix their members' paths, for example `/admin/catalog/products`. Signed export streams and action downloads stay directly below the panel or tenant prefix and encode a clustered resource as one segment, such as `catalog%2Fproducts`.

## Client protocols

POST `{panel}/mcp` serves MCP, tenant-prefixed MCP paths included. OAuth metadata uses the well-known endpoints; consent is `{panel}/oauth/authorize`, and token, registration and revocation use `/oauth/token`, `/oauth/register` and `/oauth/revoke`. GET and POST consent are browser operations; bearer routes use separate authentication.

The [HTTP API](http-api.md) lives under `{panel}/api`. Composed screens use `{panel}/screens/preview` and `{panel}/screens/{id}`; the assistant posts to `{panel}/assistant`.

## Limits

| Request | Per-minute default |
|---|---|
| Login and social login | 5 |
| Password reset | 2 per address |
| Registration | 2 per address and 2 per login |
| Verification email and emailed sign-in code | 2 |
| Email change and impersonation start | 6 |
| Second-factor challenge and password confirmation | 5 |
| Uploads, global search and live field validation | 60 |
| Export start | 10 |
| Import start | 5 |
| Discussion posts | 30 |
| Readiness | 6 |
| CSP reports | 60, maximum 64 KB per report |
| MCP | 600, maximum 4 MB body |
| OAuth metadata, token and revocation | 60 |
| Dynamic client registration | 10 |

OAuth bodies are limited to 64 KB. Actions and login configuration can apply their declared limits. A `429` response is a refusal, not a completed operation.

## See also

- Reference: [Query grammar](query.md)
- Reference: [Flash and errors](flash-and-errors.md)
- Reference: [HTTP API](http-api.md)
- Explanation: [Request lifecycle](../rust/concepts/request-lifecycle.md)
