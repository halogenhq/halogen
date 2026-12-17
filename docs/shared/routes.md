---
title: "HTTP routes and endpoint behavior"
description: Panel route families, HTTP methods, response modes, authorization gates and request limits.
type: reference
related:
  - shared/query
  - shared/flash-and-errors
  - shared/uploads
  - shared/http-api
  - shared/mcp-tools
---

Panel routes start at the panel path, `/admin` in Shop. A feature's routes exist when the panel enables that feature. A tenant or a cluster can add path segments.

`{resource}` is a resource slug, `{key}` its record's route key, `{page}` a page slug, `{field}` a field's path and `{action}` an action's name. URL segments follow the [identifier rules](schema.md#identifiers). Encode each route-key segment rather than concatenating unescaped values.

## Responses and gates

A browser GET returns HTML on the first visit and Inertia page JSON on later visits. Browser writes generally redirect to an Inertia page, carrying flash data or validation errors. JSON endpoints return their own contract definitions.

The browser stack supplies encrypted cookies, the session, the locale, the appearance, Inertia props and CSRF checks. Authentication, panel access, email verification, second-factor setup and password confirmation gates apply where required. Tenant routes add tenant identification, membership and subscription checks.

A write that takes Precognition authorizes and validates its input and writes nothing when the request carries `Precognition: true`: a `204` with `Precognition-Success: true` when the input is valid, and otherwise the answer the save would give, such as a `403`, or a `422` with its errors. `Precognition-Validate-Only` narrows the check to the fields it names. Resource stores and updates, record page and schema page saves, and action runs take it.

A denied operation can return `403`; a missing or out-of-scope record returns `404`. Invalid JSON input returns `422`, and throttling `429`. A stale browser save redirects with a conflict flash. [Flash and errors](flash-and-errors.md) tells these apart from the bearer API's preconditions.

## Assets and probes

| Method | Path | Response |
|---|---|---|
| GET | `/vendor/halogen-{renderer}/{path}` | Compressed renderer assets |
| GET | `{panel}/lang/{locale}.js` | The [module of a locale's messages](catalog.md#the-catalogs-module), compressed, or `404` for a locale without any |
| GET | `/{path}` | A file of the application's public directory that the panel loads: its theme, a stylesheet or an asset module's file, compressed |
| POST | `{panel}/csp-reports` | CSP report ingestion, when enabled |
| GET | `{panel}/ready` | `204` when ready, `503` when checks fail |
| GET | `{panel}/manifest.webmanifest` | Manifest when enabled, otherwise `404` |

Assets, messages, reports and readiness probes don't start a session. The manifest uses the browser stack.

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
| PUT | `{panel}/locale` | Switch the user's language, on the login page too |
| GET, POST | `{panel}/verify-email` | Verification prompt or resend |
| GET | `{panel}/email-change/verify`, `…/revert` | Confirm or revert email change |
| PUT | `{panel}/password` | Profile password change |
| GET | `{panel}/impersonation/{user}` | Signed impersonation start |
| DELETE | `{panel}/impersonation` | Stop impersonation |
| GET, POST | `{panel}/confirm-password` | Confirmation with a password, a second factor or a recovery code |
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

The challenge and the setup page aside, every route of this table needs a recent confirmation. Without one it returns `423`, or redirects an Inertia visit to `{panel}/confirm-password`.

A provider's management action runs for the logged-in user with its modal's input as the JSON body. An unknown provider or action returns `404`, a denied one `403` and invalid input `422`.

## Panel routes

| Method | Path | Result |
|---|---|---|
| GET | `{panel}` | Home dashboard |
| GET | `{panel}/activity` | Activity page |
| GET | `{panel}/global-search?search=…` | Authorized result groups: each resource's, then each search provider's |
| POST | `{panel}/uploads?resource=…&field=…` | Upload token |
| DELETE | `{panel}/queued-runs/{id}` | Cancel queued run |
| POST | `{panel}/user-menu/actions/{action}` | User-menu operation |
| PATCH, DELETE | `{panel}/database-notifications`, `…/{id}` | Mark read or remove notifications |
| POST | `{panel}/broadcasting/auth` | Private-channel authorization |
| GET | `{panel}/{cluster}` | Redirect to first cluster member |

An upload names what it is for in its query string: a resource's form or action, a schema page's form or header action, or a record page by its path on the record, such as `products/12/shelf`. Its multipart form holds the file alone. [Upload requests, tokens and values](uploads.md) describes the request and the token that a save sends.

## Pages and dashboards

A schema page answers at its slug. A page that submits also takes its save, its form's state, its form actions and its select options:

| Method | Path | Result |
|---|---|---|
| GET | `{panel}/{page}` | Schema page |
| PATCH | `{panel}/{page}` | Save the page's form, for a page that submits |
| POST | `{panel}/{page}/actions/{action}` | Header action |
| POST | `{panel}/{page}/form-actions/{action}` | Form action, for a page that submits |
| POST | `{panel}/{page}/form-state` | Live field-state round trip, for a page that submits |
| GET | `{panel}/{page}/fields/{field}/options` | Relationship options, for a page that submits |

A custom page answers GET `{panel}/{page}`, runs its header actions at POST `{panel}/{page}/actions/{action}`, and its declared handlers at POST `{panel}/{page}/{handler}`.

A dashboard other than the home dashboard answers GET `{panel}/{dashboard}`. Each dashboard serves its filters' options at GET `…/fields/{field}/options` and runs its header actions at POST `…/actions/{action}`; the home dashboard's use `{panel}/fields/{field}/options` and `{panel}/actions/{action}`.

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
| GET | [`/{key}/action-modal`](#record-reads) | What a record action's modal shows |
| GET | [`/{key}/expansion`](#record-reads) | Entries of a list row's expansion |
| GET | [`/{key}/record-view`](#record-reads) | What the View page shows, for a modal |
| POST | `/actions/{action}` | Resource action |
| POST | `/bulk-actions/{action}` | Selected-record action |
| POST | `/reorderings` | Save a new order of the dragged records |
| POST, DELETE | `/undo/{id}` | Execute or release undo |
| POST | `/form-state` | Live field-state round trip |
| POST | `/form-actions/{action}` | Unsaved form operation |
| GET | `/fields/{field}/options` | Relationship options |
| GET | `/fields/{field}/table` | The related resource's table, for a select that opens it |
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

### A lens's list

A lens's page is `{panel}/{resource}/lenses/{lens}`. What its list asks for goes under that path, with the same suffixes: an empty one, `/{key}/expansion`, `/{key}/columns/{column}`, `/columns/{column}/options`, `/filters/{filter}/options`, `/bulk-actions/{action}` with its modal's fields, `/exports` and `/saved-views`. Everything else of a record stays under `{panel}/{resource}`.

### What a modal's fields ask

The fields of an action's modal ask at the URL that the action's run posts to, wherever the action stands: a record, a list, a selection, a relation manager, a page, a dashboard, the user menu, the tenant menu or a multi-factor provider.

| Method | Suffix after the action's URL | Result |
|---|---|---|
| POST | `/form-state` | Live field-state round trip |
| GET | `/fields/{field}/options` | Options of a dependent, searched or relationship select |

So the customer select of Change customer loads from `{panel}/orders/{key}/actions/change-customer/fields/customer_id/options`. Each request needs the access that the run does, and runs nothing. A bulk action's names no record, so it needs the list's access alone. Attach and Associate answer the records to link in the same way.

### Request bodies

Each body is JSON and has its own contract definition.

| Request | Definition | Holds |
|---|---|---|
| A bulk action's run | `BulkActionRun` | The modal's `input` beside a `BulkSelection`: either `keys` with optional `versions`, or `all` with optional `except` |
| A saved view | `SavedViewWrite` | `name`, `query`, `layout`, `shared` and `isDefault`. A POST needs `name`, and a PATCH keeps what it leaves out. |
| A discussion's message | `DiscussionMessageWrite` | `body`, `mentions` and optional `parentId`. An edit sends no `parentId`. |

A bulk run selects some records or every one that matches. A body that mixes the two, such as `keys` beside `all`, is a `400` and runs on none.

### Record reads

The browser reads these endpoints as a modal opens or a row expands. Each sits under its record's route key.

| Suffix after `{panel}/{resource}/{key}` | Query string | Answer | Who may read it |
|---|---|---|---|
| `/action-modal` | `action` and, for a footer action, `input` | `ActionModal` | A user who may run the action on the record |
| `/expansion` | None | `EntryStates` | A user who may list the resource |
| `/record-view` | None | `RecordView` | A user who may view the record |

A footer action goes after its parent, as `publish.schedule-post`. `input` holds the parent modal's input as a JSON object, which the parent's rules validate first.

```http
GET /admin/orders/12/action-modal?action=change-customer
Accept: application/json
```

A refusal is a `403` with its message. A missing `action`, a record outside the user's query scope, or a table without an expansion is a `404`. Invalid parent input is a `422` with its fields' errors, and an `input` that isn't a JSON object a `400`. Every answer carries `Cache-Control: no-store`. On a panel that lets guests in, a guest reads an expansion and a record view as the list and the View page show them.

## Record pages and relations

A record's own pages sit under its key. The record is found within its resource's scope and the current tenant before the page's policy runs, so a key that the user can't reach answers `404`:

| Method | Suffix after `{panel}/{resource}/{key}` | Result |
|---|---|---|
| GET | `/{page}` | Record page, relation page or nested resource's list |
| PATCH | `/{page}` | Save a record page's form |
| GET | `/{page}/fields/{field}/options` | A record page's relationship options |

A record page's save carries the record's version, as the edit page's does. A relation page shows a relation manager's table on a page of the record's sub-navigation. None of these pages can take the slug of a [record read](#record-reads): the panel refuses it at boot.

A relation manager's routes sit under `{panel}/{resource}/{key}/relations/{relation}`:

| Method | Suffix | Result |
|---|---|---|
| POST | Empty | Create a related record |
| GET, PATCH | `/{related}` | Load or save a related record |
| POST | `/{related}/actions/{action}` | Row action |
| GET | `/{related}/action-modal` | What a row action's modal shows, as a [record read](#record-reads) |
| POST | `/bulk-actions/{action}` | Bulk action |
| POST | `/actions/{action}` | Attach, associate or another table action |
| POST | `/form-state` | Live field-state round trip |
| GET | `/fields/{field}/options` | Options of a select of the form |
| GET | `/fields/{field}/table`, `/actions/{action}/fields/{field}/table` | The related resource's table, for a select of the form or an action's picker that opens it |
| POST | `/exports`, `/imports` | Start export or import |
| GET | `/exports/{file}`, `/imports/example`, `/imports/{import}/failures` | Queued file, example CSV or failed rows |

## Nested resources

A nested resource's list is a page of its parent record, `{panel}/{parent}/{parent_key}/{resource}`, and POST on that path stores a record. Every other route of a resource follows beneath that prefix: `/create`, `/{key}`, `/{key}/edit`, `/{key}/actions/{action}`, `/{key}/columns/{column}`, the record reads `/{key}/action-modal`, `/{key}/expansion` and `/{key}/record-view`, `/bulk-actions/{action}`, `/reorderings`, `/exports`, `/imports`, `/saved-views`, `/form-state`, `/form-actions/{action}`, the select and filter options, and the record pages and relation managers of its own records. The parent record is checked within its resource's scope before a child record is exposed, and the nested resource's slug alone, without a parent record, answers `404`.

## Discussions

A record, or a schema page with discussions, adds `/discussion` to its path: GET reads and POST creates a message. `/discussion/mentions` searches mention candidates; PATCH or DELETE `/discussion/{message}` edits or deletes one. Returned messages and allowed operations reflect the viewer's policy.

## Tenants and clusters

Tenant pages and resources sit under `{panel}/{tenant}` unless tenant-domain routing supplies the context. Tenant-menu actions use `/tenant-menu/actions/{action}`, and billing uses the configured billing slug. Login and tenant registration stay outside tenant scope; account routes also have tenant-path registrations.

Clusters prefix their members' paths, for example `/admin/catalog/products`. Signed export streams and action downloads stay directly below the panel or tenant prefix and encode a clustered resource as one segment, such as `catalog%2Fproducts`.

## Client protocols

POST `{panel}/mcp` serves MCP, tenant-prefixed MCP paths included. OAuth metadata uses the well-known endpoints; consent is `{panel}/oauth/authorize`, and token, registration and revocation use `/oauth/token`, `/oauth/register` and `/oauth/revoke`. GET and POST consent are browser operations; bearer routes use separate authentication.

The [HTTP API](http-api.md) lives under `{panel}/api`.

## Assistant and screens

A panel with an assistant answers under `{panel}/assistant/conversations`, as the [assistant protocol](assistant-protocol.md) describes: the user's conversations, a message and its stream, the answers to proposals, following and stopping a run, and a call with its screen. Each route reads the user's own conversations in the panel and tenant, and another user's is `404`.

A panel that keeps screens adds `{panel}/screens`. Each route reads the screens of the panel and tenant that the user saved or that the team shares, and answers `404` to a user whom the assistant doesn't admit.

| Method | Path | Answers |
|---|---|---|
| `GET` | `/screens` | The page `Halogen/Screens/Index`, the user's screens first, then the shared ones |
| `POST` | `/screens` | A save, `{ "source": .. }` of a call's screen or `{ "copy": id }` of a screen that the user may open, as the user's own: `303` to its page |
| `GET` | `/screens/{id}` | The page `Halogen/Screens/Show`, each part read again as the viewer |
| `PATCH` | `/screens/{id}` | A change of its `title`, `shared` or `pinned`, by its owner alone: `403` to another user |
| `DELETE` | `/screens/{id}` | Its deletion, by its owner alone |
| `GET` | `/screens/{id}/{part}` | The part's `ScreenPartData`, under the table widget's query string for a table, and `404` for a part that the viewer can't read |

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
| Assistant messages, per user | 10, unless the panel sets another |
| Readiness | 6 |
| CSP reports | 60, maximum 64 KB per report |
| MCP | 600, maximum 4 MB body |
| OAuth metadata, token and revocation | 60 |
| Dynamic client registration | 10 |

OAuth bodies are limited to 64 KB. Actions and login configuration can apply their declared limits. An upload and an import's start count the attempt and check the user's access before they read the body, so a refused user sends no file. A `429` response is a refusal, not a completed operation.

## See also

- Reference: [Query strings and saved-view state](query.md)
- Reference: [Flash data, validation and errors](flash-and-errors.md)
- Reference: [Upload requests, tokens and values](uploads.md)
- Reference: [HTTP API requests and responses](http-api.md)
- Reference: [Assistant protocol](assistant-protocol.md)
- Explanation: [How a panel handles a request](../rust/concepts/request-lifecycle.md)
