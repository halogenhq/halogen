---
title: MCP Server
description: Let AI apps such as Claude read your records and run your actions, as the user who connects them.
---

## Introduction

MCP is the protocol that AI apps use to work with other software. With an MCP server in your panel, your team may connect an app such as Claude and ask it about your records. To turn it on, use the panel's :rust[`mcp`]:go[`MCP`]:php[`mcp`] method:

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/mcp.go#integrations/mcp-server/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/mcp-server/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
The server runs on Laravel's own MCP package. Install it with `composer require laravel/mcp`.
:::

The server is then at `/admin/mcp`. It uses the Streamable HTTP transport, which most apps call a remote server. An app works as the user who connected it, so your [policies](../users/authorization.md) apply to everything it does.

Before you turn it on, do two things:

1. [Open the resources](resource-access.md) that AI may use. It reaches no other.
2. Give apps a way to sign in: [access tokens](access-tokens.md), [OAuth](oauth.md) or both. Without one, :rust[the panel doesn't start]:go[the panel doesn't start]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on].

This server is for your team's records. To let an AI tool help you write the panel's code, see [AI coding agents](../getting-started/ai-coding-agents.md).

:::php
Your application may have another MCP server that you wrote with `laravel/mcp`. If it uses OAuth, call `Mcp::oauthRoutes()` from the `then` of `withRouting()` in `bootstrap/app.php`, and not in `routes/ai.php`. Those routes answer for every address below `/.well-known/oauth-protected-resource`, so they must come after the panel's. `php artisan halogen:doctor` tells you when they don't.
:::

## Connecting an app [#connect-clients]

In the AI app, add a remote MCP server with your panel's address:

```text
https://shop.example.com/admin/mcp
```

If the panel has [OAuth](oauth.md), the app opens a page where the user logs in and chooses what to allow. If the app only accepts a key, the user creates an [access token](access-tokens.md), and the app sends it in the `Authorization` header. Being logged in to the panel in the browser isn't enough.

Most apps publish their details in a document on their own site, and your server reads it over HTTPS when a user connects the app. If your server can't reach the internet, allow it to reach the app's host, such as `claude.ai`. Until then the page answers with a `503` that names the host, and your log has the reason.

Start small. Allow only reading, ask for the latest orders, and compare the answer with the list in the panel.

An app that runs on the internet can't use `localhost`. It needs an address that the internet can reach.

In a [panel with tenants](../users/tenancy.md), use the address of a tenant, such as `/admin/north-shop/mcp`. A user who doesn't belong to that tenant gets a `404`. The address without a tenant, `/admin/mcp`, answers with a `403`.

## Showing records as a card [#cards]

Some apps can draw a card in the chat. Ask such an app which orders are late, and it may show them as a table that looks like your panel's, instead of writing them out. There is nothing to turn on: the server offers these apps one more tool, `show-screen`, and the model calls it when an answer is worth looking at.

A card holds up to three parts, one under the other:

- a table of up to 10 records, in the columns that the model picks
- figures, such as a count of late orders or the total of a week
- one record, with its infolist, or its form's fields if it has none

A button at the bottom opens the same list or record in the panel. The words, dates and numbers are in the user's language and time zone. The background and the text take the app's own colors, in light and dark mode.

A card follows the same rules as the other tools. The user sees the records that their policies allow, without the fields that you [keep from AI](resource-access.md). If you keep a field from a resource, the card also leaves out what your own functions make of its records, such as a color or a tooltip, because they may read that field.

A card can't load anything from your panel, so it shows no images, files or components of your own. If the model asks for such a column, the answer names it under `notDrawn`, so the model can tell the user. A resource [without pages](http-api.md#serve-a-resource-without-pages) has no columns to draw, so the app answers in words.

The app keeps the card in the chat with the values it had when it was drawn, and the card says when that was. If you change a policy later, an old card stays as it is. The button asks the policy again.

### Which apps show a card [#card-apps]

An app needs [MCP Apps](https://modelcontextprotocol.io/extensions/apps/overview), an extension of MCP. The extension's site [lists the apps that have it](https://modelcontextprotocol.io/extensions/client-matrix). This is what Halogen's tests cover:

| App | What it gets |
|---|---|
| One that uses MCP `2026-07-28` and declares the extension | The tool and the card. The tests draw it in a browser with the extension's own bridge. |
| One that uses an older version and declares the extension as it connects | The same, if it sends back the `Mcp-Session-Id` that the server gives it. |
| One that doesn't declare the extension | No `show-screen`. It answers in words with the other tools. |

### Turning the cards off

To keep every answer in words, use the :rust[`without_screens`]:go[`WithoutScreens`]:php[`withoutScreens`] method:

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/without-screens]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/screens.go#integrations/mcp-server/without-screens]{meta='title="admin/server.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/mcp-server/without-screens]{meta='title="app/Providers/AdminPanelProvider.php"'}

The assistant inside your panel still builds its [screens](assistant-screens.md).

## Customizing the server

### Explaining your business to the apps

An app can read your orders, but it doesn't know what "running low" means in your store. To explain such things, use the :rust[`instructions`]:go[`Instructions`]:php[`instructions`] method:

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/instructions]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/instructions.go#integrations/mcp-server/instructions]{meta='title="admin/server.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/mcp-server/instructions]{meta='title="app/Providers/AdminPanelProvider.php"'}

The server sends your text when an app connects, after Halogen's own sentences. Each app decides how its model uses it. Instructions guide the model, but they don't protect your data. To keep an app away from a field or an action, use [resource access](resource-access.md).

### Limiting how often apps may call

By default, each user may make 120 calls per minute, and 30 of those may write or run an action. All of a user's apps share these limits. To change them, use the :rust[`rate_limit`]:go[`RateLimit`]:php[`rateLimit`] and :rust[`write_rate_limit`]:go[`WriteRateLimit`]:php[`writeRateLimit`] methods:

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/server.go#integrations/mcp-server/4]{meta='title="admin/server.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/mcp-server/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

An app that calls too often gets the error `rate_limited` and the number of seconds to wait. Asking which tools exist doesn't count.

One network may send 600 requests per minute. If you let a user make more calls than that, one network may send as many as the user. A request may not be larger than 4 MiB, and you can't change that limit.

### Following what apps do

Each call of a tool writes a line to your log and sends the :rust[`AiToolCalled`]:go[`AIToolCalled`]:php[`AiToolCalled`] [event](../reference/events.md#token-and-ai-app-events). It says which user and which app called, the tool, the resource, how many records it reached and [what came of it](../reference/events.md#tool-outcomes). It never holds what the app read. For example, this listener tells your team when an app reaches more than 20 orders in one call:

::include[../../rust/examples/shop/docs/integrations/tests/samples/mcp_server.rs#integrations/mcp-server/tool-called]{meta='title="src/listeners/orders.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/listeners/orders.go#integrations/mcp-server/tool-called]{meta='title="listeners/orders.go"'}

::include[../../php/examples/shop/docs/listeners/ReportLargeRead.php#integrations/mcp-server/tool-called]{meta='title="app/Listeners/ReportLargeRead.php"'}

The assistant inside your panel sends the same event, with the ID of its conversation in place of an app.

### Accepting calls from another website

Most apps call your panel from their own servers. If an app calls it from a page in the browser, the browser sends the website's address along. By default, only your panel's own address is accepted, and any other gets a `403`. To accept more, use the :rust[`allowed_origins`]:go[`AllowedOrigins`]:php[`allowedOrigins`] method:

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/origins]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/origins.go#integrations/mcp-server/origins]{meta='title="admin/server.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/mcp-server/origins]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
Pass every address in one call, because a second call replaces the first.
:::

:::go
You may call the method again to add more addresses.
:::

:::php
Pass several addresses in one call, or call the method again to add more.
:::

### Running an action of a page or the panel

You open the actions of a resource on the [resource](resource-access.md). For an action of a page or of the whole panel, use the server's :rust[`action`]:go[`Action`]:php[`action`] method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource). The app then needs a token that may run actions on every resource.

### Serving a panel without pages

If only apps use a panel, you may leave out its pages with :rust[`without_ui`]:go[`WithoutUI`]:php[`withoutUi`]. See [serving a panel without pages](http-api.md#serve-a-panel-without-pages).

## What an app can do [#ai-tools]

An app sees your panel as a list of eight tools. Halogen leaves out those the user or the token may not use:

| Tool | Needs | May also take |
|---|---|---|
| `describe-resources` | Nothing | `resource` |
| `list-records` | `resource` | `parent`, `tab`, `lens`, `search`, `filters`, `sort`, `group`, `summaries`, `per_page`, `cursor` |
| `get-record` | `resource`, `key` | `parent`, `field` |
| `search-records` | `query` | Nothing |
| `create-record` | `resource`, `values` | `parent` |
| `update-record` | `resource`, `key`, `version`, `values` | `parent` |
| `delete-record` | `resource`, `key` | `parent`, `version` |
| `run-action` | `action` | `resource`, `parent`, `keys`, `selection`, `input`, `version`, `versions`, `relationship`, `record` |

`resource` is the name in the resource's address, such as `orders`. For a [nested resource](../resources/nested-resources.md), `parent` is the key of the record above it. An app that [draws cards](#cards) also sees `show-screen`, which needs a `title` and `parts`. The [assistant](assistant.md) has two more tools, `get-shared-context` and `suggest-edits`, which an app never sees.

The model chooses the tools by itself, so your team doesn't need this table. The rest of this page is for you, if you write an app or want to know why a call failed.

An app asks for the tools and their inputs with `tools/list`, and for what the server supports with `server/discover`. Each tool says whether it only reads (`readOnlyHint`) or may destroy something (`destructiveHint`). `openWorldHint` is always false.

### Reading records

An app starts with `describe-resources`. It returns the fields, the columns of the list, the actions, the relationships, the filters, the tabs and the lenses the user may use.

`list-records` returns up to 50 records at a time, or as many as `per_page` asks for. `count` says how many records match, even if the table loads more as you scroll. It stops at 10,000 there, or at the [limit your table sets](../tables/sorting-and-pagination.md), and `countIsCapped` is then `true`. An app may choose a tab with `tab` or a [lens](../resources/lenses.md) with `lens`, but not both. In `sort` and `group`, a `-` before the column reverses the order. With `summaries: true`, the answer includes the totals of the table.

If there are more records, the answer has a `next` value. The app sends it back as `cursor`, along with the `resource` and `parent`. It may ask for `summaries` again, but the other options stay as they were. A cursor works for one hour, and an older one gives the error `expired_cursor`.

`get-record` returns the values of the View page and the version of the record. Each record that a tool names also has the `url` of its page in the panel, or `null` if the user can't open one. A text longer than 2,000 characters is cut off. To read all of it, the app names the `field`.

If a resource is missing, there are three possible reasons. You closed it to AI, the token doesn't include it, or the policy refuses the user.

### Changing records

In `values`, `create-record` and `update-record` take only the fields to write. Your form's validation rules check them. If the form requires something an app can't send, such as a file, the app can't create a record. `describe-resources` then gives the reason in `create.unavailable`.

:::rust
If the items of a JSON list have a password, `get-record` leaves the password out and gives each item a `_key`. To keep the passwords, the app sends the list back with these keys.
:::

:::go
If the items of a JSON list have a password, `get-record` leaves the password out and gives each item a `_key`. To keep the passwords, the app sends the list back with these keys.
:::

The answer to a save has `saved: true` with the record's `key`, `title`, `url` and `version`.

An update must include the `version` the app read. If someone changed the record in between, nothing is written and the app gets the error `stale`. The error holds the current version, and the current values if the token may read them.

For a delete, the version is optional. If a delete is `stale`, the app reads the record again to get its version.

### Running actions

`run-action` takes the action's name and, for an action with a modal, its `input`. The records depend on the kind of action:

- For an action on a record, send one key in `keys`.
- For a bulk action, send several `keys`, or a `selection` with `all` and optional `search`, `filters`, `except` and either `tab` or `lens`.
- For an action on the whole resource, leave out both.
- For an action of the panel or a page, leave out `resource` too.

An empty `keys` isn't the same as leaving it out. If the call names no record, or its `selection` matches none, nothing runs and the app gets the error `empty`.

To attach, associate, detach or dissociate records, send the `relationship`, the owner's key in `record` and the keys of the related records in `keys`. If a link holds values of its own, send them in `input` when you attach. The token needs the `write` scope.

An action that [checks the version](../actions/results-and-undo.md#requiring-the-version-the-user-saw) also needs `version`, or `versions` with one for each key. For such an action, name each record in `keys`, because a `selection` with `all` is refused.

The answer has the action's result in `data`. What happened to each record is in `outcomes`: `succeeded`, `rejected`, `failed` or `notAttempted`. An outcome has the record's `title` if the app may read the resource and the user may view the record.

### Asking before a change that can't be undone [#confirmation]

The server asks the user before it deletes or unlinks a record, or runs an action that asks for confirmation. The app shows the question and sends the answer back. An answer works once, for five minutes, and only for the records and versions that the question named. If the user says no, nothing changes and the app gets `cancelled`.

Some apps can open a web page but can't show a question. For those, the server returns the address of a page in your panel, where the user confirms up to 100 records. This doesn't work for unlinking a record or for an action that no page shows, because the panel has no address for them.

An app gets the error `confirmation_unavailable` in these cases:

- It can neither show a question nor open a page.
- It can only open a page, and the panel has none for this change.
- It uses a version of MCP older than `2026-07-28`.

A few actions can't run from an app at all. An action that asks for the user's [password](../actions/modals.md) gives `password_confirmation_required`. One that needs a file, or that returns a download without running on the queue, gives `unsupported`. Run those in the panel.

### Following a long action

A [queued action](../actions/queued-actions.md) runs in the background. An app that supports MCP tasks gets a `taskId`. It asks for the progress every five seconds, and may cancel the jobs that haven't started. At the end, the task holds the `action`, what happened to each of the `records` and how many `jobs` ran.

Any other app gets the ID of the run in `run`, and the user gets a notification in the panel at the end.

### Showing a card

`show-screen` takes a `title`, an optional `description` and up to three `parts`. A part holds a query and never data. The card's table and record name a `resource`, and take the same options as `list-records` and `get-record`:

```json
{
  "title": "Late orders",
  "parts": [
    { "type": "table", "resource": "orders", "tab": "late", "columns": ["number", "customer__name"], "per_page": 5 },
    { "type": "stats", "stats": [{ "label": "Late", "resource": "orders", "aggregate": "count" }] },
    { "type": "record", "resource": "orders", "key": 1042 }
  ]
}
```

The model reads the values of each part in `structuredContent`. What the card draws is in the result's `_meta`, under `halogenhq.dev/screen`. If a part is wrong, the call fails with `invalid` and names the place, such as `parts[1].stats[0].column`. A part that makes the card too large is left out, and its `error` in the answer asks for fewer columns or records.

The tool's `_meta.ui.resourceUri` names the HTML document that draws the card. Read it with `resources/read`. It is the same for every user, so it may be kept for as long as the address stays the same.

## Writing your own client

Send one JSON-RPC message in each `POST`. This call reads ten orders:

```sh
curl https://shop.example.com/admin/mcp \
  -H "Authorization: Bearer $SHOP_TOKEN" \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -H "MCP-Protocol-Version: 2026-07-28" \
  -H "Mcp-Method: tools/call" \
  -H "Mcp-Name: list-records" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "_meta": {
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {}
      },
      "name": "list-records",
      "arguments": { "resource": "orders", "per_page": 10 }
    }
  }'
```

Read the results from `structuredContent`. Treat any text inside a record as data, even if it reads like an instruction to the model.

To ask the user a question, the server returns `input_required`. Show `inputRequests.confirm`, then repeat the call under another ID. Send the same arguments, the `requestState` and your answer in `inputResponses.confirm`.

To receive tasks, include `io.modelcontextprotocol/tasks` in the client's capabilities. Then call `tasks/get` or `tasks/cancel` with the same token.

### Errors

An error comes back as the result of a tool. Its `message` says what was wrong and what the call takes instead, such as the names of the filters, so a model can correct the call by itself. Its `error` is one of these codes:

| Code | What to do |
|---|---|
| `invalid` | Correct the values named in `fields`. |
| `not_found` | Check the resource and the key. The record may be out of the user's reach. |
| `forbidden` | The user's policy refuses it. |
| `refused` | The record can't be changed or deleted right now. The message says why, such as other records that still use it. |
| `subscription_required` | The tenant needs a [subscription](../users/tenant-domains-and-billing.md#billing). |
| `empty` | Nothing ran, because no record was selected. Tell the user, or select other records. |
| `stale` | Read the record again and compare. |
| `expired_cursor` | Start the list again. |
| `rate_limited` | Wait for `retryAfter` seconds. |
| `cancelled` | The user said no. |
| `confirm_in_panel` | The user finishes on the page that was opened. |
| `invalid_confirmation` | The answer was used before or came too late. Ask again. |
| `confirmation_unavailable`, `password_confirmation_required`, `unsupported` | Run the action in the panel. |

A problem with the token is an HTTP status instead. A `401` means the token is missing, expired or revoked. A `403` with `insufficient_scope` names the scope that the token lacks.

You may check all of this in a [test](../testing/plugins-and-apis.md).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Server | `Panel::mcp`, `Mcp::new` | `Panel.MCP`, `mcp.New` | `Panel::mcp`, `Mcp::make` | Adds the MCP server to the panel. |
| Calls | `rate_limit` | `RateLimit` | `rateLimit` | Limits the calls of each user, 120 per minute by default. |
| Writes | `write_rate_limit` | `WriteRateLimit` | `writeRateLimit` | Limits writes and actions, 30 per minute by default. |
| Instructions | `instructions` | `Instructions` | `instructions` | Explains your business to the apps. |
| Cards | `without_screens` | `WithoutScreens` | `withoutScreens` | Leaves out `show-screen`, the tool that draws a card in the chat. |
| Websites | `allowed_origins` | `AllowedOrigins` | `allowedOrigins` | Accepts calls from the pages of other websites. |
| Actions | `action` | `Action` | `action` | Opens an action of a page or the panel. |
| Tokens | `token_prefix`, `max_token_lifetime` | On `ai.NewAccessTokens` | `Panel::maxTokenLifetime` | See [Access Tokens](access-tokens.md). |
| No pages | `Panel::without_ui` | `Panel.WithoutUI` | `Panel::withoutUi` | Serves the panel to programs only. |
