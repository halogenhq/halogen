---
title: Add the in-panel assistant
description: Configure an in-panel assistant with your provider, explicit context sharing, write approvals, application views and per-user usage limits.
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

Give Shop's team an in-panel chat that reads records, displays application controls and asks for approval before writing.

Before you start: [AI and APIs](index.md) explains access. Configure resource exposure before enabling assistant writes.

## Configure your provider

Add `Panel::assistant(Assistant::new())` to the panel and configure the provider, model and key:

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

Choose a model ID available to your provider account. Provider values are `anthropic`, `openai`, `gemini`, `mistral`, `ollama` and `openai-compatible`. Set `HALOGEN_ASSISTANT_URL` for a self-hosted or compatible endpoint. Without a provider and key, the assistant has neither a route nor a button.

Your application supplies the provider account and pays for its usage. In a panel with [tenants](../panels/tenancy.md), `Assistant::provider_using(|tenant| ..)` selects the provider per tenant.

## Store conversations

Run `laravel halogen:install --assistant` to generate a model marked `#[halogen::conversation(user = User)]` and the `halogen_conversations` migration. The table holds a ULID, owner, title, messages as JSON and timestamps.

Only the owner can read a conversation, including when another user is an admin. Configure `Assistant::retention` to set its lifetime; `halogen:prune` deletes conversations outside that period.

## Open the chat and approve writes

Use the top-bar button or **Ask the assistant** in the [command palette](../panels/command-palette.md). The chat opens beside the page, or full screen on a phone. Its conversation persists across page visits, and past conversations appear in its history. Opening the assistant loads its code.

Replies stream as sanitized Markdown. Tool steps expand to show their arguments and results. Screen readers receive message announcements, focus stays in the composer, and **Stop** interrupts a streaming reply.

The assistant uses [resource exposure](mcp-server.md#choose-what-each-resource-exposes) and calls the [MCP tools](mcp-tools.md) in the process as the signed-in user, with `read`, `write`, `delete` and `actions`. Each call still needs resource exposure and policy permission. A message takes at most 10 steps. Every write presents a confirmation naming its records, operation and input; changing the proposal requires another approval. Signed confirmation cannot override authorization or a stale version.

Writes carry origin `Assistant`, so an order's timeline can show **Sam Rivera via the assistant**.

## Share context with the provider

Context chips let you share the current page, open record, selected records or unsaved form input. They start off. Turn one on, or use **Ask about this** on the relevant page, record or selection.

Records and selections travel as references. The server reloads them through authorized reads and drops inaccessible references with a notice. Unsaved form input travels as values marked as untrusted data.

Shared targets remain attached to the conversation across visits. If you share five orders and then open Products, a request to ship them still targets those orders. Each tool call rechecks permission.

The provider receives Halogen's instructions, reachable resource descriptions, your messages, explicitly shared context and tool results. Record content and shared values are marked as data. Other users' conversations remain private.

## Display tables and widgets

The assistant can render application components inside the conversation:

| Tool | Input and result |
|---|---|
| `render-table` | A resource and its declared filters, search, sort, group and columns; rows come from its scoped query |
| `render-widget` | A widget allowed by `Assistant::widgets([..])` with validated typed filters |
| `render-data` | Model-prepared rows or figures, labelled as prepared by the assistant, without live updates or actions |

A rendered table pages, sorts and filters through `{panel}/assistant/views/{id}` without another model turn. The ID is a signed, user-bound handle on table state. Widget names outside the allowlist and invalid filters return tool errors. Shop's `RevenuePerWeek` can answer a request for weekly revenue when allowed as a [widget](../dashboards-and-widgets/index.md).

## Open a composed screen

Ask for a screen such as weekly revenue beside pending orders, then choose **Open as screen**. The preview is `{panel}/screens/preview`, and saved screens use `{panel}/screens/{id}`. **Refresh** resolves the queries; **Save** keeps the composition; **Share with the team** makes it available to colleagues; **Pin to navigation** adds it under **My screens**.

A composition contains a title and a tree from a closed catalog:

| Part | Declares |
|---|---|
| `Grid`, `Section`, `Tabs` | Layout |
| `Stat` | A resource count or a numeric column's sum, average, minimum or maximum |
| `Chart` | Line, bar, area or pie presentation, with an aggregate and grouping |
| `RecordTable` | A resource, selected table columns, filters, sort and page size |
| `RecordView` | A resource, key and selected infolist entries |
| `Markdown` | Sanitized text, without raw HTML, linking only inside the panel |

Stats and charts can filter a resource and group by an enum, relationship or date column. Date buckets are day, week, month and year. The model supplies queries rather than computed values, rows or arbitrary URLs.

The server validates the JSON Schema and resolves every named resource, column, filter, aggregate and action for the viewer. Inaccessible names, `without_fields` columns and incompatible aggregates return errors at their JSON paths. For example, a sum over a text column is invalid.

Saved screens store compositions rather than result data. Every visit resolves under that viewer's scopes, resource exposure, query scope and policies. A missing declared part shows a notice. The panel's renderer supplies the same tables, infolists, widgets and theme used on declared pages. The [`render-view` reference](mcp-tools.md#render-view) covers external clients and MCP App views.

## Suggest form values

On a shared edit form, `suggest-edits` proposes values checked against field schemas and access. **Accept** and **Dismiss** apply to individual suggestions or the full proposal. Acceptance updates the form draft. A field edited after the suggestion keeps the user's value.

For example, ask the assistant to tighten a product description and accept the proposed text. The record changes only when you choose **Save**, through the resource's update and version check.

## Ask the assistant in a discussion

Mention the assistant in a [discussion](../realtime-and-collaboration/discussions.md), or enable **Ask the assistant** in its composer. Before sending, the composer shows that the message goes to the assistant. It receives your message and the thread's earlier messages you can read, and acts with your permissions.

A public reply uses reads permitted to the discussion's audience: the record's View projection by default, plus `Discussion::agent_reads(..)`. A posted table resolves separately for each reader. Information outside that audience's access is answered privately in your sheet.

## Set usage limits

Limit messages per user, daily provider tokens and conversation retention:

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

Token accounting uses the provider's reported usage. Reaching either usage limit ends the stream with an explanatory message and prevents further provider calls until reset. Tool calls also consume MCP rate limits.

## Enable page-control interaction

The UI SDK bridge offers `createAgent` and `agentTools` without tool `execute` functions, so proposed steps pass its `allow` check. `snapshot` and `query` provide reads by default. `setValue` and `press` require resource write exposure. Publishing bridge tools to a browser agent through WebMCP's `registerTools` requires panel opt-in.

Each step checks user abilities, credential scopes and `McpAccess`. Changes still reach server handlers for authorization, validation and version checks. Schema-derived attributes restrict the controls:

| Attribute | Purpose |
|---|---|
| `data-agent-confirm` | Supplies the destructive action's confirmation sentence; `allow` checks `step.confirm` |
| `data-agent-secret` | Excludes password-hash and encrypted fields from reads |
| `data-agent-hidden` | Excludes `without_fields` fields and account security sections |

Change callbacks carry `details.source === "agent"` to record assistant origin. The bridge loads with the assistant's code and applies the same field exclusions to provider context.

## Test provider interactions

Script replies through `halogen::testing::fake_assistant()` over the framework HTTP fake:

```rust,ignore {title="tests/assistant.rs"}
let assistant = fake_assistant()
    .reply_with_tool_call(
        "list-records",
        json!({ "resource": "orders", "read": "pending" }),
    )
    .then_text("There are 12 pending orders.");
```

Assertions include `assert_assistant_called`, `assert_approval_requested`, `assert_context_sent`, `assert_rendered` and `assert_suggested`. The fake requires no provider network access.

## See also

- Reference: [MCP tools](mcp-tools.md)
- Guide: [Serve an MCP server](mcp-server.md)
- Guide: [Discuss records and pages](../realtime-and-collaboration/discussions.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
