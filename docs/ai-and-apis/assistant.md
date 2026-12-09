---
title: Add the in-panel assistant
description: Add a chat to the panel that runs on your own AI provider and acts through the MCP tools as the user, asking before writes.
type: how-to
related:
  - ai-and-apis/mcp-server
  - ai-and-apis/mcp-tools
  - realtime-and-collaboration/discussions
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
roadmap: [P56]
---

Give the shop's team a chat beside every page: "which orders from Canada are still pending?" answers with the orders table, and "ship the three oldest" asks for approval before it runs.

Before you start: the assistant calls the [MCP server's tools](mcp-tools.md) in the process, so each resource's `McpAccess` decides what it reaches. Use the resource exposure in [Serve an MCP server](mcp-server.md#choose-what-each-resource-exposes) to allow the order actions.

## Turn it on with your provider

`Panel::assistant(Assistant::new())` adds the assistant, which answers on the AI provider and model your configuration names, with your own key:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::assistant::Assistant;
use halogen_react::React;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .assistant(Assistant::new())
}
```

```ini {title=".env"}
HALOGEN_ASSISTANT_PROVIDER=anthropic
HALOGEN_ASSISTANT_MODEL=<model-id>
HALOGEN_ASSISTANT_KEY=sk-ant-...
```

Set `HALOGEN_ASSISTANT_MODEL` to a model ID available to your provider account. `HALOGEN_ASSISTANT_PROVIDER` takes `anthropic`, `openai`, `gemini`, `mistral`, `ollama` or `openai-compatible`, and `HALOGEN_ASSISTANT_URL` points at a self-hosted or compatible endpoint. Without a provider and a key, the assistant's route and button don't exist, so an application can ship the call and leave the assistant off where no key is set. Halogen ships no key, no proxy and no service of its own: the provider is yours, and so is its bill.

In a panel with [tenants](../panels/tenancy.md), `Assistant::provider_using(|tenant| ..)` chooses the provider per tenant, so each store can bring its own key.

## Keep the conversations

`laravel halogen:install --assistant` writes the conversations' model, marked `#[halogen::conversation(user = User)]`, and the migration of its table, `halogen_conversations`: a ULID, the user, a title, the messages as JSON, and timestamps. A conversation is its owner's alone; nobody else reads it, an admin included. `Assistant::retention` sets how long they stay, and `halogen:prune` deletes older ones.

## Open the assistant

A button in the top bar, and **Ask the assistant** in the [command palette](../panels/command-palette.md), open the chat in a sheet beside the page, full screen on a phone. It keeps the conversation as you move between pages, and lists your past ones. A page that never opens it doesn't load its code.

Each reply streams in. Text is rendered as sanitized Markdown. Each tool call shows as a collapsed step, **Listed 12 orders**, which expands to its arguments and result. New messages are announced to screen readers, focus stays in the composer, and **Stop** ends a reply while it streams.

## Know what it may do

The assistant calls the MCP server's tools in the process, as the signed-in user, with every scope: `read`, `write`, `delete` and `actions`. So the resources' `McpAccess` and the user's policies decide, exactly as for an AI client. A member of the staff can ask it to ship orders, which `OrderResource`'s `McpAccess` opens, and can't have it read customers, whose `McpAccess` is `none()`.

A message runs at most 10 steps. Each write asks for approval first: the chat shows the panel's own confirmation modal, naming the action, its records and its input, and runs only those arguments once you approve. A changed proposal asks again, and an approval never overrides a policy or a stale version. Each write is logged with its origin: the order's timeline reads **Sam Rivera via the assistant**.

## Share context

The composer shows what you may share as chips: the current page, the open record, the list's selection, and the open form's unsaved input. Each is off until you turn it on, or use **Ask about this** on a page, a record or a selection. Nothing else of the page reaches the provider.

A shared record or selection travels as a reference, never as rows. The server reloads it through the tools' reads, as you, so a reference you can't read is dropped with a notice. Only unsaved input travels as values, inside the block marked as untrusted data.

What you share stays the conversation's as you move on: share five pending orders, open Products, and "ship them" still names those five. Permissions are checked again at each call, so moving to another page grants nothing.

## Show tables and widgets in the chat

The assistant renders what your application declares, never layouts or code of the model's:

- **Tables.** `render-table` names a resource and, from its table's own whitelists, filters, search, sort, group and columns. The server fetches the rows through the table's scoped query for you, and the table in the chat pages, sorts and filters with no further call to the model.
- **Widgets.** `Assistant::widgets([..])` lists the [widgets](../dashboards-and-widgets/index.md) the chat may show, and `render-widget` names one with its typed filters, validated on the server. A widget not listed, or filters outside its schema, is a tool error. "Show weekly revenue" can display Shop's `RevenuePerWeek` widget. Its declared filters determine what the assistant may request.
- **Prepared data.** `render-data` shows rows or figures that the model computed in the same table and stat components, labelled as prepared by the assistant, with no live link and no actions.

## Suggest edits to a form

On an edit page whose form you've shared, `suggest-edits` proposes values for its fields. Each shows as a change on its field with **Accept** and **Dismiss**, one by one or all at once, checked against the field's schema and your access to it. Accepting writes the value into the form's draft, not the record: a field you changed after the suggestion keeps your value, and the record changes only when you save, through the normal update and its version check.

"Tighten this product's description" fills the description with a suggestion, you accept it, and the product changes when you press **Save**.

## Ask the assistant in a discussion

In a [discussion](../realtime-and-collaboration/discussions.md), mention the assistant, or turn on **Ask the assistant** in the composer, which shows that the message goes to it before you send. It receives your message and the earlier messages of the thread that you may read, and acts as you, never with another participant's permissions.

A reply it posts in the discussion uses only what the discussion's readers may read: the record's View projection by default, with `Discussion::agent_reads(..)` adding the reads your application permits. A table it posts resolves for each reader, so each sees only the rows their own scope allows. Anything beyond that, it answers privately in your own sheet.

## Limit cost and abuse

`Assistant::rate_limit` limits messages per user, and `Assistant::daily_token_budget` caps each user's tokens per day, counted from the usage the provider reports. Over either, the reply ends with a message that says so, and the provider isn't called again until the limit resets:

```rust,ignore {title="src/admin/mod.rs"}
use std::time::Duration;

use halogen::assistant::Assistant;
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).assistant(
    Assistant::new()
        .rate_limit(Limit::per_minute(10))
        .daily_token_budget(200_000)
        .retention(Duration::from_secs(90 * 24 * 60 * 60)),
)
```

Every tool call also counts against the MCP server's rate limits.

## Know what reaches the provider

The provider receives Halogen's instructions, the descriptions of the resources the user reaches, the user's messages, what they chose to share, and the results of the tools the assistant called. Tool results and shared input are marked as data, never instructions. Nothing else of the panel, its database or other users' conversations reaches it.

## Test it

`halogen::testing::fake_assistant()` scripts the provider's replies over the framework's HTTP fake, with no network:

```rust,ignore {title="tests/assistant.rs"}
let assistant = fake_assistant()
    .reply_with_tool_call(
        "list-records",
        json!({ "resource": "orders", "read": "pending" }),
    )
    .then_text("There are 12 pending orders.");
```

`assert_assistant_called`, `assert_approval_requested`, `assert_context_sent`, `assert_rendered` and `assert_suggested` read what happened. See [Test the MCP server, the API and the assistant](../testing/ai-and-api.md).

## See also

- Reference: [MCP tools](mcp-tools.md)
- Guide: [Serve an MCP server](mcp-server.md)
- Guide: [Discuss records and pages](../realtime-and-collaboration/discussions.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
