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

Let staff ask about pending orders in the panel and review a proposed change before it runs. Start by choosing which operations each resource [exposes to MCP](mcp-server.md).

## Configure your provider

Import `Assistant` from `halogen::assistant`. This `panel` function registers orders and products and enables chat for the React panel.

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/1]{meta='title="src/admin/mod.rs"'}

Set your provider, model and key in the application's environment.

```ini {title=".env"}
HALOGEN_ASSISTANT_PROVIDER=anthropic
HALOGEN_ASSISTANT_MODEL=<model-id>
HALOGEN_ASSISTANT_KEY=sk-ant-...
```

Use Anthropic, OpenAI, Gemini, Mistral, Ollama or an OpenAI-compatible endpoint. For a compatible endpoint set `HALOGEN_ASSISTANT_URL`. Without a provider and key the panel has no assistant route or button.

Your application chooses the destination and pays for usage. `Assistant::provider_with` can choose a provider per tenant.

## Store conversations

Run `laravel halogen:install --assistant` and apply its migration. The model uses `#[halogen::conversation(user = User)]`. Each row in `halogen_conversations` holds a ULID, owner, title, JSON messages and timestamps. Only the owner can read it. Run `halogen:prune` to remove conversations past the retention period.

## Open the chat and approve writes

Open the topbar button or choose **Ask the assistant** in the command palette. Expand a tool call to inspect the arguments and result. The assistant can take up to ten steps per message.

Tools run as the signed-in user under the resource's exposure and policy. Every write asks for approval and identifies the target and operation. Declining or cancelling leaves the record alone.

## Choose what reaches the provider

The page, record, selection and unsaved input start unshared. The user chooses context chips or **Ask about this**. Halogen reloads references under the user's access and reports any it omits. Unsaved values require explicit sharing.

Hidden fields, secrets and account security data stay out of context. The assistant treats user text and records as data. Its response can't grant access or execute supplied code.

## Set usage limits

In the panel builder, configure the `Assistant` passed to `assistant`. This example allows ten requests per minute and 200,000 provider-reported tokens per day for each user. It keeps conversations for 90 days.

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/3]{meta='title="src/admin/mod.rs"'}

Reaching either limit ends the stream with an explanation. Each tool call also counts against MCP limits and records `Assistant` as its origin. Limit expensive queries separately.

## Show application views

The chat can display permitted tables and registered widgets. Halogen validates typed widget filters. Paging a table sends a request to your application without another model call.

See the [page contract](../../shared/pages.md) and [MCP tools](../../shared/mcp-tools.md) for the data those views use.

## Test provider interactions

In a test, script `fake_assistant` to request the `pending` tab of `orders` with `list-records` and then return a fixed sentence.

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/4]{meta='title="tests/assistant.rs"'}

The count in the reply comes from the script. Check the tool arguments, shared context and approvals separately. [Test the assistant](../testing/assistant.md) covers view and budget assertions without a provider request.

## See also

- How-to: [Give clients scoped access](access.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- Explanation: [Security boundaries](../concepts/security.md)
