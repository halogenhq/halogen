---
title: Introduction
description: Let your team ask an assistant about their records, and let AI apps and scripts work with the same data.
type: explanation
related:
  - ai-and-api/resource-access
  - ai-and-api/assistant
  - ai-and-api/mcp-server
  - ai-and-api/http-api
prerequisites:
  - users/authorization
---

## Introduction

Your team opens the panel in a browser. This section covers the other ways to reach the same records: an assistant beside the page, AI apps such as Claude, and scripts.

The assistant is the one your team sees. It answers questions about your records and proposes changes for the user to approve. You may add it to a panel in a few lines:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/turn-on]{meta='title="app/Providers/AdminPanelProvider.php"'}

You also need a table for the conversations and a key from an AI provider. The [assistant page](assistant.md) explains both.

## Choosing what you need [#three-doors]

Start from who, or what, will use your records:

| Who asks | What to add | How they sign in |
|---|---|---|
| Your team, inside the panel | The [assistant](assistant.md) | They are already logged in |
| Your team, from an AI app such as Claude | The [MCP server](mcp-server.md), at `/admin/mcp` | [OAuth](oauth.md) or an [access token](access-tokens.md) |
| A script or another service | The [HTTP API](http-api.md), at `/admin/api` | An [access token](access-tokens.md) or [OAuth](oauth.md) |

You may use one of them or all three in the same panel. None of them is on until you add it.

If you want an AI tool that helps you write code instead, see [AI coding agents](../getting-started/ai-coding-agents.md). That tool reads your project, and never your customers' records.

## Deciding what each one may do

You decide on each resource, in two separate places:

- The :rust[`ai`]:go[`AI`]:php[`ai`] method covers the assistant and the MCP server. A resource without it may be read, and nothing else.
- The :rust[`api`]:go[`API`]:php[`api`] method covers the HTTP API. A resource without it is closed.

For example, you may let the assistant ship one order at a time, and let a script ship a whole pallet. Neither choice changes the buttons your team sees on the page.

:::warning
Every resource of the panel can be read by the assistant and by AI apps as soon as you turn them on. [Choose what AI can do](resource-access.md) first, above all on resources that hold private data.
:::

## How your rules still apply

Whoever asks, the request runs as one of your users. Halogen checks the same [policies](../users/authorization.md) as it does on the page. If a user may not delete an order, the assistant and their scripts can't delete it for them either.

A few other things also stay the same:

- A record outside the user's reach looks as if it doesn't exist.
- A form's [validation rules](../forms/validation.md) check what a model or a script sends.
- An action runs the same code as its button, so an order ships in one way.
- The [hooks](../resources/lifecycle-hooks.md) around a save run here too.
- The [activity log](../resources/activity-log.md) records who made a change and where it came from.

With an app or a script, one more rule applies. The user chooses what the token may do, so it often allows less than the user's own account. To ship orders, for example, a token needs the `actions` scope.

In a [panel with tenants](../users/tenancy.md), each tenant has its own address for the MCP server and the HTTP API. The user must also belong to that tenant.

## Who approves a change

The three differ in one way that matters. The assistant asks the user before it writes anything. An AI app asks before it deletes or unlinks a record, or runs an action that asks for confirmation. The HTTP API writes at once, so put any review before your script sends the request.

Two people may change the same record at the same time. Your team sees a conflict on the form, an AI app gets the error `stale`, and a script gets the status `412`. The last two receive the current values and version along with the error, so they can decide what to do.

## Where to go next

1. Read [Choosing What AI Can Do](resource-access.md) and go through your resources.
2. Add the [assistant](assistant.md), the [MCP server](mcp-server.md) or the [HTTP API](http-api.md).
3. For the last two, let users connect with [access tokens](access-tokens.md) or [OAuth](oauth.md).
4. Write a [test](../testing/plugins-and-apis.md) that proves what stays closed.
