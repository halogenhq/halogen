---
title: Add the in-panel assistant
description: Configure an in-panel assistant with your provider, explicit context sharing, write approvals, application views and per-user usage limits.
type: how-to
related:
  - integrations/mcp-server
  - testing/mcp
  - shared/mcp-tools
  - concepts/three-doors
prerequisites:
  - integrations
roadmap: [P56]
---

Add a chat that reads permitted records and proposes work for the signed-in user to approve. Configure [resource MCP exposure](mcp-server.md) before enabling assistant tools.

## Configure your provider

Register the assistant on the panel:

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

Supply your provider account and model:

```ini {title=".env"}
HALOGEN_ASSISTANT_PROVIDER=anthropic
HALOGEN_ASSISTANT_MODEL=<model-id>
HALOGEN_ASSISTANT_KEY=sk-ant-...
```

The provider choices include Anthropic, OpenAI, Gemini, Mistral, Ollama and OpenAI-compatible endpoints. Use `HALOGEN_ASSISTANT_URL` for a compatible endpoint. Without the required provider configuration there is no assistant route or button.

The application controls where data goes and pays for usage. `Assistant::provider_with` can select the provider for a tenant.

## Store conversations

`laravel halogen:install --assistant` generates the conversation model, macro and migration. It stores the owner, title, JSON messages and timestamps under a ULID. Only the owner can read a conversation. Configure retention and run `halogen:prune` for expired conversations.

## Open the chat and approve writes

The top-bar button and command palette open chat. Resource tools use the signed-in user's exposure and policies. Every proposed write requires approval. Approval identifies the operation and target; a denied or cancelled proposal writes nothing.

## Choose what reaches the provider

Page, record, selection and unsaved-input context starts unshared. The user enables individual context chips or chooses **Ask about this**. References are reloaded on the server under the user's access; inaccessible references are dropped with a notice. Unsaved values are sent only when explicitly shared.

Records and user text remain untrusted data. Hidden fields, secrets and account-security content are excluded. A model response cannot grant access or execute supplied code.

## Set usage limits

Bound requests and provider-reported token usage:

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

Limits apply per user. Reaching either ends the stream with an explanation. Tool calls also consume MCP limits and log assistant origin. Budgeting provider usage doesn't replace limits on expensive application queries.

## Show application views

The assistant can return permitted tables and widgets through application controls. Widget registrations restrict which widgets it may render, and their typed filter inputs are validated. Paging a rendered table uses application requests without asking the provider to recreate it.

The shared [page contract](../../shared/pages.md) and [MCP tools](../../shared/mcp-tools.md) describe browser and protocol data. Server declarations remain the authority for exposed resources and writes.

## Test provider interactions

Script tool calls and text with the provider fake:

```rust,ignore {title="tests/assistant.rs"}
let assistant = fake_assistant()
    .reply_with_tool_call(
        "list-records",
        json!({ "resource": "orders", "read": "pending" }),
    )
    .then_text("There are 12 pending orders.");
```

Assert shared context, requested approvals and permitted rendering without a provider network call. [Test the assistant](../testing/mcp.md#script-the-assistant) covers the fake and budget assertions.

## See also

- How-to: [Give clients scoped access](access.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- Explanation: [Security boundaries](../concepts/security.md)
