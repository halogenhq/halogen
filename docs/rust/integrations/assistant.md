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

Let staff ask about pending orders in the panel and review a proposed change before it runs. Start by choosing what each resource [opens to AI](mcp-server.md#choose-what-each-resource-opens). One `fn ai` rules the assistant and the MCP server.

## Configure your provider

Import `Assistant` from `halogen::assistant`. This `panel` function registers orders and products and turns the chat on:

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/1]{meta='title="src/admin/mod.rs"'}

Set the provider, the model and the key in the application's environment:

```ini {title=".env"}
HALOGEN_ASSISTANT_PROVIDER=anthropic
HALOGEN_ASSISTANT_MODEL=<model-id>
HALOGEN_ASSISTANT_KEY=sk-ant-...
```

The providers are Anthropic, OpenAI, Gemini, Mistral, Ollama and any OpenAI-compatible endpoint, whose address goes in `HALOGEN_ASSISTANT_URL`. Without a provider and a key, the panel has no assistant route and no button.

Your application chooses where the requests go and pays for them. `Assistant::provider_with` chooses a provider for each tenant.

## Store conversations

Run `laravel halogen:install --assistant` and apply its migration. The generated model carries `#[halogen::conversation]`, which takes `user = ..` only when the panel's user isn't `crate::models::User`, as the other stores do.

Each row of `halogen_conversations` holds a ULID, its owner, a title, the messages as JSON and timestamps. Only the owner reads it. `halogen:prune` deletes conversations past the retention period.

## Open the chat and approve writes

The button in the top bar and **Ask the assistant** in the command palette open the chat. Expand a tool call to read its arguments and its result. The assistant takes at most ten steps for a message.

Tools run as the signed-in user, under the resource's `fn ai` and its policy. Every write asks for approval first, and names its record and its operation. Declining or cancelling leaves the record as it was.

## Choose what reaches the provider

The page, the record, the selection and unsaved input start unshared. The user shares them with context chips or **Ask about this**. Halogen loads each reference again under the user's access, and says which it left out. Unsaved values go only when the user shares them.

Hidden fields, secrets and account security data never reach the provider. The assistant reads the user's text and the records as data: a reply grants no access and runs no code that it was given.

## Set usage limits

Configure the `Assistant` that the panel's `assistant` takes. This one allows each user ten requests a minute and 200,000 tokens a day, as the provider reports them, and keeps conversations for 90 days:

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/3]{meta='title="src/admin/mod.rs"'}

Past either limit, the stream ends with a message that says so. Each tool call also counts against the MCP server's limits, and its write's origin is `Assistant`, with the conversation's ID. Limit expensive queries on their own.

## Show application views

The chat shows the tables and registered widgets that the user may see. Halogen validates a widget's typed filters. Paging a table sends a request to your application, with no further call to the model.

The [page contract](../../shared/pages.md) and the [MCP tools](../../shared/mcp-tools.md) describe the data of these views.

## Test provider interactions

In a test, script `fake_assistant` to ask `list-records` for the `pending` tab of `orders` and then answer with a fixed sentence:

::include[../../../rust/examples/shop/samples/roadmap/integrations/assistant.rs#integrations/assistant/4]{meta='title="tests/assistant.rs"'}

The count in the reply comes from the script. Check the tool's arguments, the shared context and the approvals on their own. [Test the assistant](../testing/assistant.md) covers the views and the budgets without a request to a provider.

## See also

- How-to: [Give clients scoped access](access.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
