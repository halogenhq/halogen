---
title: Routes
description: Find the endpoints of a panel, what each one answers, how it reports an error and how often you may call it.
---

## Introduction

This page lists the endpoints that a panel uses in the browser. If you want to read or change records from another system, use the [HTTP API](../ai-and-api/http-api.md) instead. It has a stable address and its own tokens.

Every path here starts at the panel, so `global-search` means `/admin/global-search` in a panel at `/admin`. A path that starts with a slash starts at the domain. Read the panel's address from `panel.path`, because it also holds the tenant. The [OAuth endpoints](#ai-clients-and-screens) are the exception and never have a tenant. A resource in a cluster has the cluster in front of its slug, and a nested resource has its parent record.

Requests use the session cookie. Each request that writes also needs the CSRF token, which Inertia sends for you. Ask for `application/json` when you want data and not a page.

A record that this user can't reach answers `404`, as if it didn't exist. If they reach the record but may not do what the request asks, the answer is `403`.

## Panel

These endpoints belong to the whole panel:

| Request | Does |
|---|---|
| `GET` the panel's path | Shows the dashboard. |
| `GET global-search?search=…` | Finds records for the command palette. |
| `GET saved-views` | Lists the [saved views](../tables/tabs-and-saved-views.md) that the command palette finds. |
| `GET idle` | Answers `secondsLeft`, the time before an [idle login](renderer-contract.md#when-the-user-is-idle) ends, and `loginSecondsLeft`, the time before the login ends anyway. Each is missing if the panel has no such limit. `404` if it has neither. |
| `POST idle` | Counts as the user's activity. Answers `204`, or `404` if no panel of the application logs out idle users. |
| `GET activity` | Shows the activity log. |
| `POST activity/exports` | Exports the activity log, if its table has an `exporter`. Answers with a signed link to the file. |
| `PUT locale` | Changes the language of the user. |
| `POST uploads` | [Takes a file](#uploads). |
| `POST broadcasting/auth` | Lets the page listen to a [channel](broadcasts.md). |
| `PATCH database-notifications`, `PATCH database-notifications/{id}` | Marks all notifications, or one, as read. |
| `DELETE database-notifications`, `DELETE database-notifications/{id}` | Deletes them. |
| `DELETE queued-runs/{id}` | Cancels a queued action. |
| `POST user-menu/actions/{action}`, `POST tenant-menu/actions/{action}` | Runs an action of a menu. |

These don't need a user:

| Request | Answers |
|---|---|
| `GET lang/{locale}.js` | The [translated messages](catalog-and-icons.md#the-catalogs-module). |
| `GET manifest.webmanifest` | The manifest of the panel, if users may install it. |
| `GET ready` | `204` if the panel can work, or `503` if a table, a column or the disk is missing. |
| `POST csp-reports` | Takes the browser's reports about the security policy. |
| `GET /vendor/halogen-{renderer}/{path}` | A file of the renderer. |

## Accounts

A panel only has the endpoints of the features that it turns on:

| Request | Does |
|---|---|
| `GET`, `POST login` | Shows the login page, and logs in. A panel without a password login has no `POST`. |
| `GET`, `POST login/passkey` | Answers what the browser needs for a passkey, and logs in with it. |
| `POST logout` | Logs out. |
| `GET`, `POST register` | Creates an account. |
| `GET`, `POST forgot-password` | Sends a link to reset the password. |
| `GET reset-password/{token}`, `POST reset-password` | Sets another password with the link. |
| `GET`, `POST verify-email` | Asks the user to verify their address, and sends the link again. |
| `GET verify-email/verify` | Verifies the address, from the link in the email. |
| `GET`, `POST confirm-password` | Asks who the user is before an important action. A `GET` that asks for JSON gets the props of the page, and a right answer that asks for JSON gets `201`. |
| `GET confirm-password/status` | Says whether the user confirmed recently, as `{ "confirmed": true }`. |
| `POST confirm-password/codes` | Sends another code for that page. |
| `GET auth/{provider}/redirect`, `GET auth/{provider}/callback` | Logs in with another service, such as GitHub. |
| `GET email-change/verify`, `GET email-change/revert` | Confirms or cancels a change of address, from a link in an email. |
| `GET impersonation/{user}`, `DELETE impersonation` | Starts and stops using the panel as another user. The first one needs a signed link. |

The profile adds a few more. `PUT password` changes the password, and a `DELETE` to the profile's own path deletes the account. `POST access-tokens` and `DELETE access-tokens/{id}` manage the tokens for AI clients, and `DELETE ai-clients/{id}` disconnects one.

### Two-factor authentication

These paths start with `multi-factor-authentication/`:

| Request | Does |
|---|---|
| `GET`, `POST challenge` | Asks for the second factor at login. |
| `POST challenge/codes` | Sends another code. |
| `GET set-up` | Asks a user to turn on a second factor when the panel requires it. |
| `GET app/create`, `POST app`, `DELETE app` | Sets up an authenticator app, turns it on, and turns it off. |
| `POST app/recovery-codes` | Replaces the recovery codes. |
| `POST email/codes`, `POST email`, `DELETE email` | Sends a code by email, turns email on, and turns it off. |
| `GET passkeys/create`, `POST passkeys`, `DELETE passkeys/{id}` | Adds and removes a passkey. |
| `POST {provider}/actions/{action}` | Runs an action of a provider that the application wrote. |

`GET /.well-known/passkey-endpoints` tells password managers where users manage their passkeys.

## Resources

These paths start at a resource, such as `orders`. A [lens](../resources/lenses.md) has the same endpoints for its list, under `lenses/{lens}`.

| Request | Does |
|---|---|
| `GET` the resource's path | Shows the list. |
| `GET create`, `POST` the resource's path | Shows the form for a record, and creates it. |
| `GET {key}`, `GET {key}/edit` | Shows a record, or its form. |
| `PATCH {key}` | Saves a record, at the [version](#versions) that the user saw. |
| `PATCH {key}/columns/{column}` | Saves one cell of the table, as `value`. It needs the version too. |
| `POST reorderings` | Saves the order of the rows. `keys` lists the key of every row in its place. A tree sends one move: `key`, `parent`, `before` and the [`version`](#versions) of the row, which a move to another parent needs. Without a parent, the row is at the top, and without `before`, it is the last under its parent. |
| `GET columns/{column}/options`, `GET filters/{filter}/options` | Finds options for a select in a cell or a filter. |
| `GET filters/{filter}/fields/{field}/options` | Finds options for a select in the form of a filter. |
| `POST saved-views`, `PATCH saved-views/{id}`, `DELETE saved-views/{id}` | Saves, changes or deletes a view of the list. |

A view takes `name`, `query`, `layout`, `shared` and `isDefault`. The name is required when you save a view. When you change one, a key that you leave out stays as it is.

### Actions

A button on the page runs an action with one of these:

| Request | Runs |
|---|---|
| `POST actions/{action}` | An action of the header or the toolbar. |
| `POST {key}/actions/{action}` | An action on one record. `delete` is one of them. If its state in the page has a [`version`](#versions), send it. |
| `POST bulk-actions/{action}` | An action on several records. |
| `POST form-actions/{action}` | An action of the form. |
| `POST undo/{id}` | Undoes the last action. |
| `DELETE undo/{id}` | Gives up the chance to undo it. |

A bulk action takes the form of its modal in `input`, and the rows in one of two ways. Name them in `keys`, with their [`versions`](#versions) if the action has `requiresVersion`. Or send `all: true` for every row that matches the list, with the ones to leave out in `except`, if there are any. If you send both, the answer is `400`. The user sees one toast for all the rows.

An action may make a file. The answer then sends the browser to a signed link that works once. Follow the address that the server gives, and don't build it yourself. If the server has kept the file instead, it returns to the page with the [`file`](#flash-and-errors) in the flash.

The notification of an action on the queue opens its file with `POST queued-runs/files?file={token}` under the panel's path, which returns with the same `file`. The address is the `runUrl` of the notification's button.

The first three endpoints have two more under them, for the form in the modal. `POST form-state` works out the form after a change, and `GET fields/{field}/options` finds options for a select. `form-actions` has neither. It takes the values of the page's form in `state` and those of its modal in `input`.

### Imports and exports

These endpoints move records in and out of a file:

| Request | Does |
|---|---|
| `POST exports` | Starts an export. |
| `GET exports/{file}`, `GET exports/streams/{token}` | Downloads the file. The second one needs a signed link. |
| `POST imports` | Starts an import. |
| `GET imports/example` | Downloads an example file. |
| `GET imports/{import}/failures` | Downloads the rows that failed. |
| `POST imports/retry/{import}` | Imports again what is left of a file. |

### The data of a record [#record-reads]

Some parts of a page load on their own, as JSON. Each one checks the user's access again, and the browser never stores it:

| Request | Answers |
|---|---|
| `GET {key}/action-modal?action=…` | What the modal of an action starts with, for this record. |
| `GET {key}/expansion` | The content below a row that the user opened. |
| `GET {key}/record-view` | The record for the side panel. |
| `GET {key}/peek?entries[]=…` | A few entries of the record for the card beside a related value. Without names, those outside the lazy sections. The answer is a `RecordPeek`. |
| `GET {key}/activity/{entry}/restore` | What restoring an earlier value would change, and the record's `version`. A `POST` with the names of the `fields` restores them, at [that version](#versions). |

An action may open another one from its modal. Name both with a dot, as in `publish.schedule-post`, and send the values of the first modal as a JSON object in `input`. If the JSON is broken the answer is `400`, and if a value is refused it is `422`.

### Fields

A field of a form may need the server while the user types. These paths start with `fields/{field}/`:

| Request | Does |
|---|---|
| `GET options` | Finds options for a select. |
| `GET table` | Shows the table to choose a record from. |
| `GET mentions` | Finds people to mention in a rich text. |
| `GET`, `POST option-form` | Shows the form that creates an option, and creates it. |
| `GET`, `PATCH option-form/{key}` | Shows the form that edits an option, and saves it at its [version](#versions). |
| `GET`, `POST blocks/{block}` | Shows the form of a block in a rich text, and draws its preview. |
| `POST blocks/{block}/preview` | Draws a block that is already in the text. |

On an edit page, add the key of the record to the query, as in `fields/customer_id/options?record=42`. The panel then answers for the field that the edit page shows. Without `record`, it answers for the create page.

`POST form-state` works out the whole form after a change, for fields that depend on each other.

### Related records

A table of related records lives under `{key}/relations/{relation}`. `POST` creates a related record there. `GET {related}` reads one for its modal, and `PATCH {related}` saves it at its [version](#versions). Actions, bulk actions, fields, filters, imports and exports work as they do above.

### Discussions and shared editing

A record or a page may have a discussion:

| Request | Does |
|---|---|
| `GET discussion` | Reads the messages. |
| `POST discussion` | Adds a message, with `body`, `mentions` and, for a reply, `parentId`. With `asksAssistant`, the assistant answers it. |
| `GET discussion/mentions` | Finds people to mention. |
| `PATCH discussion/{message}`, `DELETE discussion/{message}` | Changes or deletes a message. Deleting an answer that runs stops it. |
| `POST discussion/{message}/answer` | Asks the assistant again, where its answer failed. |

The `answer` of a message says that the assistant wrote it: its `status` and, once it is done, what it `read`. Only one answer runs at a time in a discussion. Until it ends, another question gets a `409`.

A field that several people edit at once uses `{key}/fields/{field}/collaboration`. [Broadcasts](broadcasts.md#collaboration) explains it.

## Pages

A custom page or a dashboard has its own path. The page of a record is under `{key}/`.

| Request | Does |
|---|---|
| `GET` the page's path | Shows the page. |
| `PATCH` the page's path | Saves its form. If its `record` has a [`$version`](#versions), send it. |
| `POST {page}/{handler}` | Calls a function that the developer wrote for the page. |
| `POST {page}/actions/{action}`, `POST {page}/form-actions/{action}` | Runs an action of the header or the form. |
| `POST {page}/form-state`, `GET {page}/fields/{field}/options` | Works out the form, and finds options. |

On a dashboard, `fields/{field}/options` finds options for its filters. A dashboard that [users arrange](../widgets/dashboards.md#layouts) has two more:

| Request | Does |
|---|---|
| `PUT {page}/layout` | Saves the user's layout. |
| `DELETE {page}/layout` | Goes back to the declared layout. |

A layout has `widgets`, the shown ones in their order, each with a `name` and a `columnSpan` if the user chose one, and `hidden`, the names of the others. Both are required. The home dashboard's path is `layout`, under the panel's.

## AI clients and screens

An AI client talks to `POST mcp`, under the panel or under a tenant. To ask the user for access, it uses these endpoints. They are always under the panel, also when the client works in one tenant:

| Request | Does |
|---|---|
| `GET oauth/authorize`, `POST oauth/authorize` | Shows the [consent page](page-props.md#oauth-authorize), and sends the user's answer. |
| `POST oauth/token` | Gives the client a token, or another one when the first runs out. |
| `POST oauth/revoke` | Ends the access of a token. |
| `POST oauth/register` | Registers a client. It only exists if the panel [lets clients register themselves](../ai-and-api/oauth.md). |

[MCP Server](../ai-and-api/mcp-server.md) and [OAuth](../ai-and-api/oauth.md) explain both.

The [screens](../ai-and-api/assistant-screens.md) that a user saved have these endpoints:

| Request | Does |
|---|---|
| `GET screens`, `GET screens/{id}` | Shows the list, or one screen. |
| `GET screens/{id}/{part}` | Reads the data of one part of it. |
| `POST screens` | Saves a screen, from a `source` or as a `copy` of another. Send one of the two. |
| `PATCH screens/{id}` | Changes its `title`, `source`, `shared` or `pinned`. |
| `DELETE screens/{id}` | Deletes it. |

A screen always shows the data of the person who looks at it. Only its owner may change it. The assistant's conversations have [a page of their own](assistant-protocol.md).

## Versions

Two people may open the same record. So that the second save doesn't overwrite the first, a write names the version that the user saw.

A page shows the version of its record as `$version` in `record`, those of the rows in `recordVersions`, and the one that an action needs in `version` of the action's state. Each is a text with quotes, such as `"WyI1IiwzXQ"`. Send it back exactly as you received it, and never read into it.

If the URL names the record, send its version in the `If-Match` header:

```http
PATCH /admin/posts/5
If-Match: "WyI1IiwzXQ"

{ "title": "TypeScript 6.1" }
```

If the body names the record, the version goes beside its key. The move of a row in a tree has `version` beside `key`. A bulk action has `versions` beside `keys`, with the version of each record by its key.

| Version | Answer |
|---|---|
| The record's own | Halogen writes. |
| An older one, or the one of another record | [Nothing is written](#a-save-that-comes-too-late). |
| `*` | Halogen writes over whatever is there. |
| None | `428`, and nothing is written. An Inertia visit returns to its page with a toast. |

In core, `ifMatch(version)` returns the header, or none for a record without a version.

A resource may turn the check off. Its pages then have no versions, and it doesn't need any. A request that only validates doesn't need one either.

## Messages after a save [#flash-and-errors]

Most requests that write answer with a redirect, and Inertia loads the page again. A few answer with JSON, such as an upload, a discussion message or a shared text. After a redirect, the page may carry a message in Inertia's `flash`. Show it once:

| Key | Holds |
|---|---|
| `toasts` | The messages to show, in their order. |
| `iconNodes` | The drawings of the icons in those messages. |
| `openUrl` | A URL to open in another tab. |
| `file` | The [details of the file](records-and-queries.md#files) that an action made. If it has a `viewer`, open it over the page. Otherwise, go to its `downloadUrl`. |
| `revealedValues` | The values that an action made, such as a key, with a `title`, an optional `description` and a `label` for each. Show them in a dialog that copies each value and stays until the user closes it with its button. The user sees them only this once. |
| `option` | The option that a user just created or edited, for its select. |
| `recoveryCodes` | The codes for two-factor authentication. The user sees them only this once. |
| `conflict` | What another user saved in the meantime. |
| `undone` | The [run of the assistant](assistant-protocol.md#undoing-a-run) that the user undid. |

A toast has a `title` and a `status`, which is `success`, `warning`, `danger` or `info`. `body` is plain text. `bodyHtml` is HTML that the server has cleaned. `duration` is in milliseconds, or `persistent` for a toast that stays. Without one, a `danger` toast stays and any other closes after five seconds.

### A save that comes too late

If someone else saved the record while the user was typing, nothing is written. `conflict.theirs` holds the current values, and `conflict.version` the current version. Show the user both, and send that version when they save again. Any other write, such as an action or a cell, returns with a `danger` toast.

The conflict comes first. If a value was refused too, its error comes with the next save.

## Errors

These are the answers that you may receive in place of the usual one:

| Status | Meaning |
|---|---|
| `400` | The request makes no sense, such as a bulk action with both `keys` and `all`. |
| `401` | The session has ended. Ask the user to log in again. If the JSON has `reason: "idle"`, the user was idle for too long or the login reached its limit. |
| `403` | The user may not do this. With the header `X-CSRF-Error: token-mismatch`, the page is too old. An Inertia visit then returns to the page with a toast. |
| `404` | It doesn't exist, or the user can't reach it. |
| `422` | A value was refused. |
| `423` | The user must confirm who they are first. If the answer has `Retry-After`, another request is using the session, so try again. |
| `428` | The request needs the [version](#versions) of the record. |
| `429` | Too many requests. `Retry-After` says how many seconds to wait. |

When a visit fails, the server answers with the page `Halogen/Error`. From `500` on, the page and the toast of a failed save have a `requestId`, the ID that the server's log has of the request. Show it, so a user can send it to the people who run the panel. For a `429`, stay on the page and show the toasts of the answer, so the user loses nothing. `refusalToast` in core returns a toast for the other refusals that shouldn't replace the page, or nothing when the error page should show. The HTTP API uses another format, [problem details](https://github.com/halogenhq/halogen/blob/main/contract/v1/errors.schema.json).

### Validation errors

If a value is refused, keep what the user typed. On a page, the `errors` prop has the first message of each field. In a JSON answer, you receive all of them:

```json
{
  "message": "The quantity must be at least 1.",
  "errors": { "items.0.quantity": ["The quantity must be at least 1."] }
}
```

The path leads to the field. This one is the quantity of the first line of an order.

### Validating while the user types

You may check a form without saving it. Send it to the endpoint that saves it, with the header `Precognition: true`. To check only a few fields, name them in `Precognition-Validate-Only`, separated by commas. The name of a repeater also covers the fields inside it.

If the values are fine, the answer is `204` with `Precognition-Success: true`. Otherwise it is what the save would answer.

## Uploads [#uploads]

A file goes to the server as soon as the user chooses it. The form then sends a token in its place. This request uploads the manual of a product:

```http
POST /admin/uploads?resource=products&field=manual
Accept: application/json
```

The body is multipart data with one part, named `file`. The query says where the file goes, so that the server can check the user's access before it reads the body:

| Key | Holds |
|---|---|
| `resource` | The slug of the resource, for a form of a resource. |
| `record` | The key of the record that the form edits or the action runs on. |
| `page` | The whole path of the page under the panel, for a form of a page. A page of a record includes the record, as in `orders/10320/invoice`. It is empty for the dashboard. Send it in place of `resource`. |
| `action` | The name of the action, for a form in a modal. For an action in the footer of another modal, put the first action in front, as in `publish.schedule-post`. |
| `field` | The name of the field. Inside a repeater or a block, use the path without the numbers, as in `speakers.headshot`. |

The answer is a token:

```json
{ "token": "opaque-upload-token" }
```

Put the token in the field's value and save the form. The server checks the file again and moves it to its place. The value of a file field may be a token, the path of a file that is already stored, a list of both, or `null` for none.

A token works for 24 hours. It only works in this session, for this form and this field.

If the file itself is refused, for example because it is too large, the answer is `422` with the reason in `errors.file`. If the user may not upload to this field, it is `403`. If they can't reach the record, it is `404`. The `uploadError` function of `@halogenhq/core/upload` reads the reason.

## Rate limits

The server limits how often a user or a network may call some endpoints. A network is one IPv4 address, or a block of IPv6 addresses (`/64`). These are the defaults for one minute:

| Request | Limit |
|---|---|
| Uploads, the global search, checking a form while the user types | 60 for each user. A guest shares the limit of the network. |
| Posting and editing discussion messages | 30 for each user, in all discussions of the same kind, such as those of orders |
| Starting an export, starting an import | 10 and 5 for each user |
| Failed logins | 5 for the user, and a separate limit for the network. A login with a passkey only has the second one. |
| Failed confirmations and second factors | 5 |
| Asking for a link to reset the password | 2 for the network |
| Registration, setting the password with the link | 2 for the network, and 2 for the account |
| Asking for a verification email, a change of address or a code by email | 2 for each user |
| Opening a link that verifies an address | 6 for each user |
| Links that change an address, starting an impersonation | 6 for the user, and 6 for the network |
| `ready` | 6 for the network |
| `GET login/passkey` and `/.well-known/passkey-endpoints` | 60 for the network |
| Security policy reports | 60 for the network. A report may have 64 KiB. |
| `mcp` | 600 for the network. A request may have 4 MiB. |
| `oauth/token`, `oauth/revoke` and the details about the server | 60 for the network, and 60 for each client that asks for a token. A request may have 64 KiB. |
| `oauth/register` | 10 for the network |

The HTTP API has [limits of its own](../ai-and-api/http-api.md). So has the [assistant](assistant-protocol.md#limits).
