---
title: "HTTP routes and endpoint behavior"
description: Panel route families, HTTP methods, response modes, authorization gates and request limits.
type: reference
related:
  - shared/query
  - shared/flash-and-errors
  - shared/uploads
  - integrations/http-api
  - integrations/mcp-server
---

Panel routes start at the panel's path, `/admin` in Shop. A feature's routes exist when the panel turns that feature on, and a tenant or a cluster adds path segments.

`{resource}` is a resource slug, `{key}` its record's route key, `{page}` a page slug, `{field}` a field's path and `{action}` an action's name. URL segments follow the [identifier rules](schema.md#identifiers). Encode each route key as a segment of its own rather than joining unescaped values.

## Responses and gates

A browser GET answers HTML on the first visit and Inertia page JSON on later visits. A browser write redirects to an Inertia page, with flash data or validation errors. A JSON endpoint answers its own contract definition.

The browser stack supplies encrypted cookies, the session, the locale, the appearance, Inertia props and the CSRF check. Authentication, panel access, email verification, second-factor setup and password confirmation gate the routes that need them. Tenant routes add tenant identification, membership and subscription checks.

A write that takes Precognition authorizes and validates its input and writes nothing when the request carries `Precognition: true`. It answers `204` with `Precognition-Success: true` when the input is valid, and otherwise what the save would answer, such as a `403`, or a `422` with its errors. `Precognition-Validate-Only` narrows the check to the fields that it names. Resource stores and updates, record page and schema page saves, and action runs take it.

A denied operation answers `403`, and a missing or out-of-scope record `404`. Invalid JSON input answers `422`, and a throttle `429`. A stale browser save redirects with a conflict flash. [Flash and errors](flash-and-errors.md) tells these apart from the bearer API's preconditions.

## Assets and probes

| Method | Path | Response |
|---|---|---|
| GET | `/vendor/halogen-{renderer}/{path}` | The renderer's assets, compressed |
| GET | `{panel}/lang/{locale}.js` | The [module of a locale's messages](catalog.md#the-catalogs-module), compressed, or `404` for a locale without any |
| GET | `/{path}` | A file of the application's public directory that the panel loads: its theme, a stylesheet or an asset module's file, compressed |
| POST | `{panel}/csp-reports` | A Content Security Policy report, when the panel collects them |
| GET | `{panel}/ready` | `204` when ready, `503` when a check fails |
| GET | `{panel}/manifest.webmanifest` | The manifest when the panel has one, otherwise `404` |

Assets, messages, reports and readiness probes start no session. The manifest uses the browser stack.

## Login and accounts

The authentication slugs below are the defaults, which configured slugs replace.

| Method | Path | Result |
|---|---|---|
| GET, POST | `{panel}/login` | Login form and submission |
| GET, POST | `{panel}/login/passkey` | Passkey sign-in: the WebAuthn request options, uncached, then the browser's `credential` and `remember` |
| GET | `/.well-known/passkey-endpoints` | Where a password manager adds and manages the user's passkeys, as `enroll` and `manage`. The first panel with a passkey sign-in on a host answers it |
| GET, POST | `{panel}/forgot-password` | Password-reset request |
| GET | `{panel}/reset-password/{token}` | Reset form |
| POST | `{panel}/reset-password` | Reset submission |
| GET, POST | `{panel}/register` | Registration |
| GET | `{panel}/auth/{provider}/redirect`, `…/callback` | Social sign-in |
| POST | `{panel}/logout` | End the session |
| PUT | `{panel}/locale` | Switch the user's language, on the login page too |
| GET, POST | `{panel}/verify-email` | Verification prompt or resend |
| GET | `{panel}/email-change/verify`, `…/revert` | Confirm or revert an email change |
| PUT | `{panel}/password` | Profile password change |
| DELETE | The profile's `{panel}/{page}` | Delete the user's own account after a recent confirmation, and log out |
| GET | `{panel}/impersonation/{user}` | Signed start of impersonation |
| DELETE | `{panel}/impersonation` | Stop impersonation |
| GET, POST | `{panel}/confirm-password` | Confirmation with a password, a second factor or a recovery code |
| POST | `{panel}/confirm-password/codes` | Send a confirmation code |
| POST | `{panel}/access-tokens` | Create a personal access token, whose secret shows once |
| DELETE | `{panel}/access-tokens/{id}`, `{panel}/ai-clients/{id}` | Revoke the user's own token or AI client |

An admin revokes another user's at `{panel}/{resource}/{key}/access-tokens/{id}` and `…/ai-clients/{id}`, under the resource's policy.

## Second factors

Every path in this table starts with `{panel}/multi-factor-authentication`. `{provider}` is the ID of a provider of the application's or a plugin's own.

| Method | Suffix | Result |
|---|---|---|
| GET, POST | `/challenge` | Login challenge and answer |
| POST | `/challenge/codes` | Send a sign-in code |
| GET | `/set-up` | Required setup page |
| GET | `/app/create` | Prepare an authenticator secret |
| POST, DELETE | `/app` | Turn on or remove the authenticator |
| POST | `/app/recovery-codes` | Replace the recovery codes |
| POST, DELETE | `/email` | Turn on or remove the email factor |
| POST | `/email/codes` | Send a setup code |
| GET | `/passkeys/create` | Prepare a passkey's registration |
| POST | `/passkeys` | Register a passkey |
| DELETE | `/passkeys/{id}` | Remove a passkey |
| POST | `/{provider}/actions/{action}` | Run a provider's management action, such as its setup |

The challenge and the setup page aside, every route of this table needs a recent confirmation. Without one it answers `423`, or redirects an Inertia visit to `{panel}/confirm-password`.

A provider's management action runs for the logged-in user with its modal's input as the JSON body. An unknown provider or action answers `404`, a denied one `403` and invalid input `422`.

## Panel routes

| Method | Path | Result |
|---|---|---|
| GET | `{panel}` | Home dashboard |
| GET | `{panel}/activity` | Activity page |
| GET | `{panel}/global-search?search=…` | Authorized result groups: each resource's, then each search provider's |
| POST | `{panel}/uploads?resource=…&field=…` | Upload token |
| DELETE | `{panel}/queued-runs/{id}` | Cancel a queued run |
| POST | `{panel}/user-menu/actions/{action}` | Run a user-menu action |
| PATCH, DELETE | `{panel}/database-notifications`, `…/{id}` | Mark notifications read or remove them |
| POST | `{panel}/broadcasting/auth` | Private-channel authorization |
| GET | `{panel}/{cluster}` | Redirect to the cluster's first member |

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

A custom page answers GET `{panel}/{page}`, runs its header actions at POST `{panel}/{page}/actions/{action}`, and runs its declared handlers at POST `{panel}/{page}/{handler}`.

A dashboard other than the home dashboard answers GET `{panel}/{dashboard}`. Each dashboard serves its filters' options at GET `…/fields/{field}/options` and runs its header actions at POST `…/actions/{action}`. The home dashboard's are `{panel}/fields/{field}/options` and `{panel}/actions/{action}`.

## Resources

| Method | Suffix after `{panel}/{resource}` | Result |
|---|---|---|
| GET | Empty | List page |
| GET | `/create` | Create page |
| POST | Empty | Store a record |
| GET | `/{key}` | View page |
| GET | `/{key}/edit` | Edit page |
| PATCH | `/{key}` | Update the record |
| PATCH | `/{key}/columns/{column}` | Save an editable cell |
| GET | `/columns/{column}/options` | Options of an editable select column |
| POST | `/{key}/actions/{action}` | Record action, the built-in delete included |
| GET | [`/{key}/action-modal`](#record-reads) | What a record action's modal shows |
| GET | [`/{key}/expansion`](#record-reads) | Entries of a list row's expansion |
| GET | [`/{key}/record-view`](#record-reads) | What the View page shows, for a modal |
| POST | `/actions/{action}` | Resource action |
| POST | `/bulk-actions/{action}` | Action on the selected records |
| POST | `/reorderings` | Save the order of the dragged records |
| POST, DELETE | `/undo/{id}` | Run or release an undo |
| POST | `/form-state` | Live field-state round trip |
| POST | `/form-actions/{action}` | Form action on unsaved input |
| GET | `/fields/{field}/options` | Relationship options |
| GET | `/fields/{field}/table` | The related resource's table, for a select that opens it |
| GET, POST | `/fields/{field}/option-form` | An option's create form and its save |
| GET, PATCH | `/fields/{field}/option-form/{key}` | An option's edit form and its save |
| GET | `/fields/{field}/mentions` | An editor's mention candidates |
| GET, POST | `/fields/{field}/blocks/{block}` | A block's form and its submitted preview |
| POST | `/fields/{field}/blocks/{block}/preview` | A stored block's preview |
| GET | `/filters/{filter}/options` | Filter options |
| POST | `/exports` | Start an export |
| GET | `/exports/{file}`, `/exports/streams/{token}` | A queued export's file, or the signed stream of a streamed format |
| POST | `/imports` | Start an import |
| GET | `/imports/example`, `/imports/{import}/failures` | The example CSV, or an import's failed rows |
| POST | `/imports/retry/{import}` | Run a failed import again, its **Try again** |
| GET | `/action-downloads/{token}` | Signed download of an action's file |
| POST | `/saved-views` | Create a saved view |
| PATCH, DELETE | `/saved-views/{id}` | Change or remove a view that the user owns |
| GET, POST | `/{key}/fields/{field}/collaboration` | Synchronize a collaborative draft |

A delete through the browser is an action's POST. The bearer API's DELETE belongs to its own protocol. An export's file carries the media type of the format that wrote it.

### A lens's list

A lens's page is `{panel}/{resource}/lenses/{lens}`. What its list asks for goes under that path, with the same suffixes: an empty one, `/{key}/expansion`, `/{key}/columns/{column}`, `/columns/{column}/options`, `/filters/{filter}/options`, `/bulk-actions/{action}` with its modal's fields, `/exports` and `/saved-views`. Everything else of a record stays under `{panel}/{resource}`.

### What a modal's fields ask

The fields of an action's modal ask at the URL that the action's run posts to, wherever the action stands: a record, a list, a selection, a relation manager, a page, a dashboard, the user menu, the tenant menu or a multi-factor provider. The dialog of an export or an import asks at `/exports` or `/imports` the same way.

| Method | Suffix after the action's URL | Result |
|---|---|---|
| POST | `/form-state` | Live field-state round trip |
| GET | `/fields/{field}/options` | Options of a dependent, searched or relationship select |

So the customer select of Change customer loads from `{panel}/orders/{key}/actions/change-customer/fields/customer_id/options`. Each request needs the access that the run needs, and runs nothing. A bulk action's request names no record, so it needs the list's access alone. Attach and Associate find the records to link the same way.

### Request bodies

Each body is JSON with its own contract definition.

| Request | Definition | Holds |
|---|---|---|
| A bulk action's run | `BulkActionRun` | The modal's `input` beside a `BulkSelection`: either `keys` with optional `versions`, or `all` with optional `except` |
| A saved view | `SavedViewWrite` | `name`, `query`, `layout`, `shared` and `isDefault`. A POST needs `name`, and a PATCH keeps what it leaves out. |
| A discussion's message | `DiscussionMessageWrite` | `body`, `mentions` and an optional `parentId`. An edit sends no `parentId`. |

A bulk run selects some records or every record that matches. A body that mixes the two, such as `keys` beside `all`, answers `400` and runs on none.

### Record reads

The browser reads these endpoints as a modal opens or a row expands. Each sits under its record's route key.

| Suffix after `{panel}/{resource}/{key}` | Query string | Answer | Who may read it |
|---|---|---|---|
| `/action-modal` | `action` and, for a footer action, `input` | `ActionModal` | A user who may run the action on the record |
| `/expansion` | None | `EntryStates` | A user who may list the resource |
| `/record-view` | None | `RecordView` | A user who may view the record |

A footer action's name follows its parent's, as `publish.schedule-post`. `input` holds the parent modal's input as a JSON object, which the parent's rules validate first.

```http
GET /admin/orders/12/action-modal?action=change-customer
Accept: application/json
```

A refusal is a `403` with its message. A missing `action`, a record outside the user's query scope, or a table without an expansion is a `404`. Invalid parent input is a `422` with its fields' errors, and an `input` that isn't a JSON object a `400`. Every answer carries `Cache-Control: no-store`. On a panel that lets guests in, a guest reads an expansion and a record view as the list and the View page show them.

## Record pages and relations

A record's own pages sit under its key. The panel finds the record within its resource's scope and the current tenant before the page's policy runs, so a key that the user can't reach answers `404`:

| Method | Suffix after `{panel}/{resource}/{key}` | Result |
|---|---|---|
| GET | `/{page}` | Record page, relation page or nested resource's list |
| PATCH | `/{page}` | Save a record page's form |
| GET | `/{page}/fields/{field}/options` | A record page's relationship options |

A record page's save carries the record's version, as the edit page's does. A relation page shows a relation manager's table on a page of the record's sub-navigation. None of these pages may take the slug of a [record read](#record-reads), which the panel refuses at boot.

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
| POST | `/exports`, `/imports` | Start an export or an import |
| GET | `/exports/{file}`, `/imports/example`, `/imports/{import}/failures` | A queued export's file, the example CSV or an import's failed rows |
| POST | `/imports/retry/{import}` | Run a failed import again |

## Nested resources

A nested resource's list is a page of its parent record, `{panel}/{parent}/{parent_key}/{resource}`, and POST on that path stores a record. Every other route of a resource follows beneath that prefix: `/create`, `/{key}`, `/{key}/edit`, `/{key}/actions/{action}`, `/{key}/columns/{column}`, the record reads `/{key}/action-modal`, `/{key}/expansion` and `/{key}/record-view`, `/bulk-actions/{action}`, `/reorderings`, `/exports`, `/imports`, `/saved-views`, `/form-state`, `/form-actions/{action}`, the select and filter options, and the record pages and relation managers of its own records. The panel checks the parent record within its resource's scope before it exposes a child record, and the nested resource's slug alone, without a parent record, answers `404`.

## Discussions

A record, or a schema page with discussions, adds `/discussion` to its path: GET reads its messages and POST posts one. `/discussion/mentions` searches the people to mention, and PATCH or DELETE `/discussion/{message}` edits or deletes a message. The messages, and the operations that each answer allows, follow the viewer's policy.

## Tenants and clusters

Tenant pages and resources sit under `{panel}/{tenant}`, unless a tenant domain supplies the tenant. Tenant-menu actions use `/tenant-menu/actions/{action}`, and billing uses the configured billing slug. Login and tenant registration stay outside any tenant, and the account routes answer under the tenant's path too.

A cluster prefixes its members' paths, as `/admin/catalog/products`. Signed export streams and action downloads stay directly below the panel's or the tenant's prefix, and encode a clustered resource as one segment, such as `catalog%2Fproducts`.

## Client protocols

POST `{panel}/mcp` serves MCP, and in a panel with tenants POST `{panel}/{tenant}/mcp` too. OAuth metadata answers at the well-known endpoints. Consent is `{panel}/oauth/authorize`, and the token, registration and revocation endpoints are `/oauth/token`, `/oauth/register` and `/oauth/revoke`. GET and POST of the consent page are browser operations, and the bearer routes authenticate on their own.

The [HTTP API](../integrations/http-api.md#requests-and-responses) lives under `{panel}/api`.

## Assistant and screens

A panel with an assistant answers under `{panel}/assistant/conversations`, as the [assistant protocol](assistant-protocol.md) describes: the user's conversations, a message and its stream, the answers to proposals, following and stopping a run, and a call with its screen. Each route reads the user's own conversations in the panel and tenant, and another user's is `404`. Every route answers `404` without a provider, to a user whom the assistant doesn't admit, and while an admin acts as someone else.

A panel that keeps screens adds `{panel}/screens`. Each route reads the screens of the panel and tenant that the user saved or that the team shares, with a provider or without one. It answers `404` to a user whom the assistant doesn't admit and while an admin acts as someone else. A write's body is the contract's `SavedScreenWrite`.

| Method | Path | Answers |
|---|---|---|
| GET | `/screens` | The page `Halogen/Screens/Index`, the user's screens first, then the shared ones, each in title order |
| POST | `/screens` | A save as the user's own, private and unpinned, from `source`, a call's screen, or `copy`, a screen that the user may open, with an optional `title`. A `302` to its page, or a `422` for a body with both or neither |
| GET | `/screens/{id}` | The page `Halogen/Screens/Show`, each part read again as the viewer |
| PATCH | `/screens/{id}` | A change of its `title`, `shared` or `pinned`, or its queries replaced from a call's `source`, by its owner alone, then a redirect to its page. A `403` to another user, and to a share by a user who may not share screens |
| DELETE | `/screens/{id}` | Its deletion, by its owner alone, then a redirect to `/screens` |
| GET | `/screens/{id}/{part}` | The part's `ScreenPartData`, under the table widget's query string for a table, or a `404` for a part that the viewer can't read |

## Limits

A network is an IPv4 address or an IPv6 `/64`. A guest's live field validation counts by network.

| Request | Per-minute default | Counted by |
|---|---|---|
| Failed logins, social ones among them | 5 | Login on a network |
| Failed logins, social and passkey ones among them | 5, unless the panel sets another | Network |
| Passkey sign-in options and passkey endpoints | 60 each | Network |
| Password confirmation | 5 | User on a network |
| Failed password confirmations | As failed logins | Network |
| Second-factor challenge | 5 | User |
| Password reset link | 2 | Network |
| New password | 2 | Network, and email |
| Registration | 2 | Network, and login |
| Email change request, verification email and emailed sign-in code | 2 | User |
| Email change links | 6 | Network, and user |
| Impersonation start | 6 | Network, and user |
| Uploads, global search and live field validation | 60 | User |
| Export start | 10 | User |
| Import start | 5 | User |
| Discussion posts | 30 | User |
| Assistant messages | 10, unless the panel sets another | User |
| Readiness | 6 | Network |
| CSP reports | 60, at most 64 KB a report | Network |
| MCP | 600, at most 4 MB a body | Network |
| OAuth metadata, token and revocation | 60 | Network |
| OAuth token | 60 | Client |
| Dynamic client registration | 10 | Network |

An OAuth body holds 64 KB at most. Actions and the login configuration apply their own declared limits. An upload and an import's start count the attempt and check the user's access before they read the body, so a refused user sends no file. A `429` is a refusal, never a completed operation.

## See also

- Reference: [Query strings and saved-view state](query.md)
- Reference: [Flash data, validation and errors](flash-and-errors.md)
- Reference: [Upload requests, tokens and values](uploads.md)
- Reference: [HTTP API requests and responses](../integrations/http-api.md#requests-and-responses)
- Reference: [Assistant protocol](assistant-protocol.md)
- Explanation: [How a panel handles a request](../rust/concepts/request-lifecycle.md)
