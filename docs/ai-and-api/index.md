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

Your team opens the panel in a browser. There are three more ways to reach the same records: an assistant beside the page, AI apps such as Claude, and scripts. This section covers all three.

The assistant is the one your team sees in the panel. It answers questions about your records and proposes changes for the user to approve. Adding it takes a few lines:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/turn-on]{meta='title="app/Providers/AdminPanelProvider.php"'}

It also needs tables for the conversations and a key from an AI provider. The [assistant page](assistant.md) shows how to set up both.

## Choosing what you need [#three-doors]

Start from who, or what, will use your records:

| Who asks | What to add | How they sign in |
|---|---|---|
| Your team, inside the panel | The [assistant](assistant.md) | They are already logged in |
| Your team, from an AI app such as Claude | The [MCP server](mcp-server.md), at `/admin/mcp` | [OAuth](oauth.md) or an [access token](access-tokens.md) |
| A script or another service | The [HTTP API](http-api.md), at `/admin/api` | An [access token](access-tokens.md) or [OAuth](oauth.md) |

You may add one of them or all three to the same panel. Each one is off until you add it.

If you want an AI tool that helps you write code, see [AI coding agents](../getting-started/ai-coding-agents.md) instead. That tool reads your project, and never your customers' records.

## Deciding what each one may do

You decide this on each resource, in two separate methods:

- :rust[`ai`]:go[`AI`]:php[`ai`] covers the assistant and the MCP server. Without it, both may read the resource and do nothing else.
- :rust[`api`]:go[`API`]:php[`api`] covers the HTTP API. Without it, the resource is closed to scripts.

For example, you may let the assistant ship one order at a time, and let a script ship a whole pallet. The buttons your team sees on the page stay as they are.

:::warning
As soon as you turn on the assistant or the MCP server, they can read every resource of the panel. [Choose what AI can do](resource-access.md) first, above all on resources that hold private data.
:::

## How your rules still apply

Every request runs as one of your users. Halogen checks the same [policies](../users/authorization.md) as it does on the page. If a user may not delete an order, neither the assistant nor a script can delete it for them.

The rest of your panel's rules apply too:

- A record outside the user's reach looks as if it doesn't exist.
- A form's [validation rules](../forms/validation.md) check what a model or a script sends.
- An action runs the same code as its button, so there is one way to ship an order.
- The [hooks](../resources/lifecycle-hooks.md) around a save run here too.
- The [activity log](../resources/activity-log.md) records who made a change and where it came from.

An app or a script also has a token. The user chooses what the token may do, so it often allows less than their own account. To ship orders, for example, a token needs the `actions` scope.

In a [panel with tenants](../users/tenancy.md), the MCP server and the HTTP API have an address for each tenant. The user must belong to that tenant.

## Who approves a change

The assistant asks the user before every change. An AI app asks before it deletes or unlinks a record, or runs an action that asks for confirmation. The HTTP API writes at once, so review a change before your script sends it.

Two people may change the same record at the same time. Your team then sees a conflict on the form, an AI app gets the error `stale`, and a script gets the status `412`. For an edit, an app or a script also receives the current version, and the current values if its token may read them.

## Where to go next

1. Read [Choosing What AI Can Do](resource-access.md) and go through your resources.
2. Add the [assistant](assistant.md), the [MCP server](mcp-server.md) or the [HTTP API](http-api.md).
3. For the last two, let users connect with [access tokens](access-tokens.md) or [OAuth](oauth.md).
4. Write a [test](../testing/plugins-and-apis.md) that proves what stays closed.
