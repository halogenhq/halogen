---
title: Routes and responses
description: Find a panel endpoint, choose the expected response and handle validation, stale saves and temporary uploads.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/broadcasts
  - shared/assistant-protocol
---

Start with the URL the panel supplies. Keep the tenant path or domain and any cluster prefix. A nested resource starts under its parent record. A key outside the current scope returns `404`.

## Panel and account routes

Paths below start at the panel unless they begin with `/`. Use the session and send the CSRF token on writes. Page visits use Inertia. Ask for `application/json` on background reads.

| Method | Path and result |
|---|---|
| GET | Panel home, `activity`, `global-search?search=…`, `manifest.webmanifest`, `lang/{locale}.js`, `/vendor/halogen-{renderer}/{path}` or `ready` (`204` or `503`) |
| GET, POST | `login`, `login/passkey`, `forgot-password`, `register`, `verify-email`, `confirm-password` |
| GET | `reset-password/{token}`, `auth/{provider}/redirect`, `auth/{provider}/callback`, `email-change/verify`, `email-change/revert`, `impersonation/{user}`, `/.well-known/passkey-endpoints` |
| PUT | `locale`, `password` |
| POST | `reset-password`, `confirm-password/codes`, `logout`, `access-tokens`, `broadcasting/auth`, `csp-reports`, `user-menu/actions/{action}`, `tenant-menu/actions/{action}` |
| DELETE | Profile path, `impersonation`, `access-tokens/{id}`, `ai-clients/{id}`, `queued-runs/{id}` |
| PATCH, DELETE | Mark read or remove `database-notifications` together or by `/{id}` |

Under `multi-factor-authentication`, GET and POST `challenge`. GET `set-up`, `app/create` or `passkeys/create`. POST `challenge/codes`, `app/recovery-codes`, `email/codes`, `passkeys` or `{provider}/actions/{action}`. POST or DELETE `app` and `email`. DELETE `passkeys/{id}`.

## Resources

Append these suffixes to the resource URL. A lens uses `lenses/{lens}` for list operations. Keep record pages under the resource.

| Method | Suffix and result |
|---|---|
| GET | Root lists records. `create`, `{key}` and `{key}/edit` open pages. |
| POST | Root creates. `reorderings` saves row order. |
| PATCH | `{key}` saves a record, `{key}/columns/{column}` a cell. |
| GET | `columns/{column}/options`, `filters/{filter}/options` |
| POST | `actions/{action}`, `{key}/actions/{action}` including delete, `bulk-actions/{action}` |
| POST, DELETE | `undo/{id}` applies or releases an undo. |
| POST | `saved-views`, `exports`, `imports`, `imports/retry/{import}` |
| PATCH, DELETE | `saved-views/{id}` changes or removes an owned view. |
| GET | `imports/example`, `imports/{import}/failures`, `exports/{file}`, signed `exports/streams/{token}` and `action-downloads/{token}` |

Send bulk `input` with `keys` and optional `versions`, or `all` with optional `except`. Mixing them returns `400`. A bulk run flashes one summary toast.

Saved views take `name`, `query`, `layout`, `shared` and `isDefault`. POST requires a name. PATCH preserves omitted fields.

### Record reads

GET these JSON responses under `{key}`. Each read checks access and uses `no-store`.

| Suffix | Response |
|---|---|
| `action-modal?action=…` | `ActionModal` for an allowed action. For `publish.schedule-post`, pass the parent's JSON object as `input`. Malformed input returns `400`, failed validation `422`. |
| `expansion` | `EntryStates` for a list reader |
| `record-view` | `RecordView` for a record viewer |
| `peek?entries[]=…` | `RecordPeek` for a record viewer: the named entries of the infolist, or those outside its lazy sections |

### Pages, forms and relations

GET a page or dashboard by path and PATCH a submitting form there. A custom handler takes POST at `{page}/{handler}`. GET filter options at `fields/{field}/options` under the dashboard, using the panel root for home. Record pages follow `{key}/`. POST header `actions/{action}`, `form-actions/{action}` or `form-state`. Under an action URL, POST `form-state` or GET `fields/{field}/options`.

Under a resource's `fields/{field}`, GET `options`, `table` or `mentions`. GET and POST `option-form` to create, GET and PATCH `option-form/{key}` to edit. GET and POST `blocks/{block}` for its form and preview. POST `blocks/{block}/preview` for stored content.

Under `{key}/relations/{relation}`, POST to create, GET or PATCH `{related}` to load or save. Managers also support row and table actions, bulk actions, form state, pickers, imports and exports.

GET or POST `discussion` on a record or page. Send `body`, `mentions` and, for replies, `parentId`. GET `discussion/mentions`. PATCH or DELETE `discussion/{message}`. For [collaboration](broadcasts.md), GET or POST `{key}/fields/{field}/collaboration`.

### Clients and screens

POST `mcp` at the panel or tenant URL. GET or POST `oauth/authorize` for consent. POST `oauth/token`, `oauth/register` or `oauth/revoke`. Bearer requests under `api` use [problem details](https://github.com/halogenhq/halogen/blob/main/contract/v1/errors.schema.json).

GET or POST `screens` to list or save. Supply either `source` or `copy`. GET `screens/{id}` as the viewer. GET `screens/{id}/{part}` for part data. Owners can PATCH `title`, `shared`, `pinned` or `source`, or DELETE the screen. [Conversations](assistant-protocol.md) have separate routes.

## Flash and errors [#flash-and-errors]

Read optional [flash keys](https://github.com/halogenhq/halogen/blob/main/contract/v1/flash.schema.json) once after a redirect. Show `toasts` in order with `iconNodes`. Each has `title` and `status` (`success`, `warning`, `danger`, `info`). Treat `body` as text and `bodyHtml` as sanitized markup. Duration takes milliseconds or `persistent`.

`openUrl` opens another tab. `option` updates a select. Show `recoveryCodes` once. A stale save flashes `conflict`. Compare `theirs` with the draft and use the returned `version` for a retry.

### Validation errors

Preserve input. Page `errors` maps dotted paths to first messages. JSON `422` includes all messages.

```json
{"message":"The quantity must be at least 1.","errors":{"items.0.quantity":["The quantity must be at least 1."]}}
```

Send `Precognition: true` and optionally comma-separated paths in `Precognition-Validate-Only`. Parent paths cover children. Success returns `204` with `Precognition-Success: true` without saving.

A JSON `401` requires sign-in. A `423` requires confirmation. Check `403` for `X-CSRF-Error: token-mismatch`. Inertia can redirect back with an expiry toast. Failed visits show `Halogen/Error`. A `429` refuses the request.

## Uploads [#uploads]

### Upload request

```http
POST /admin/uploads?resource=products&field=manual
Accept: application/json
```

Send only `file` as multipart data. Put the [target](https://github.com/halogenhq/halogen/blob/main/contract/v1/uploads.schema.json) in the query. Choose `resource` with optional `record`, or `page` with its panel-relative path. Use an empty `page` for home and the full panel-relative path on a record page. Add `action` for a modal, joining parent and footer action names with a dot. Use dotted `field` paths without item indices, including block names.

Authorization and throttling precede body reads. Handle `403` for denial, `404` for missing targets and `422` for file rules. Use `uploadError` to display the first `errors.file` message.

```json
{"token":"opaque-upload-token"}
```

The upload lasts 24 hours. The save checks access and validation again. Submit the session-bound `token` for this field and target, a stored path, an array for multiple files or `null` to clear.

## Limits

Defaults count attempts per minute. A network is an IPv4 address or IPv6 `/64`.

| Requests | Limit |
|---|---|
| Upload, global search, live validation | 60 per user, guest validation by network |
| Discussion posts, exports, imports | 30, 10 and 5 per user respectively |
| Failed login, confirmation, second-factor challenge | Five. Login also counts failures across the network. |
| Registration, password reset request or submission | Two per network |
| Verification email, change request, emailed code | Two per user |
| Email change links, impersonation | Six per user and network |
| Readiness | Six per network |
| Passkey options and endpoints, CSP reports | 60 per network. Reports allow 64 KiB. |
| MCP | 600 per network, 4 MiB per body |
| OAuth metadata, token, revocation | 60 per network, token also 60 per client. Registration allows ten per network. OAuth bodies allow 64 KiB. |
