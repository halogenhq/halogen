---
title: Assistant
description: Add a side panel where users can ask about records, share a form and approve changes before they run.
type: how-to
related:
  - integrations/resource-access
  - integrations/screens
  - shared/assistant-protocol
  - test-and-deploy/test-extensions
prerequisites:
  - integrations
api:
  rust: halogen::assistant::Assistant
  go: halogenhq.dev/halogen/assistant.Assistant
---

Give staff an assistant that answers order questions and proposes changes for them to review.

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Assistant | `Panel::assistant` | `Panel.Assistant` | Registers the assistant on the host panel. |
| History | `conversations` | `Conversations` | Registers the required conversation store. |
| Access | `visible_for` | `VisibleFor` | Restricts access to users with this ability. |
| Introduction | `description` | `Description` | Describes the assistant in an empty conversation. |
| Starters | `suggestions`, `suggestions_with` | `Suggestions`, `SuggestionsFunc` | Offers up to four questions. More fixed questions fail boot. A callback shows its first four. |
| Instructions | `instructions` | `Instructions` | Adds application rules to the model's instructions. |
| Shortcut | `key_bindings` | `KeyBindings` | Replaces `mod+j`. |
| Action | `action` | `Action` | Offers a [page or panel action](resource-access.md#open-an-action-outside-a-resource) for approval. |
| Provider | `provider`, `provider_with` | `Provider`, `ProviderFunc` | Overrides the environment for everyone or per user. |
| Messages | `rate_limit` | `RateLimit` | Defaults to ten per minute per user and panel. |
| Daily tokens | `daily_token_budget`, `without_daily_token_budget` | `DailyTokenBudget`, `WithoutDailyTokenBudget` | Changes or removes the daily allowance of 1,000,000 tokens per user. |
| Steps | `max_steps` | `MaxSteps` | Allows 1 to 50 model calls per run, ten by default. |
| History lifetime | `retention` | `Retention` | Sets when `halogen:prune` removes conversations, by default 90 days after the last message. |

## Keep conversations private

Run `laravel halogen:install --assistant`. :go[Add the printed migration entries to `All` in `database/migrations/migrations.go`.] Apply the migrations before serving requests. The store encrypts titles and messages and separates conversations by owner, panel and tenant.

::include[../../rust/examples/shop/src/models/conversation.rs#integrations/assistant/conversation-model]{meta='title="src/models/conversation.rs"'}

::include[../../go/examples/shop/admin/conversations.go#integrations/assistant/conversation-model]{meta='title="admin/conversations.go"'}

Every panel user can open the assistant by default. Restrict it to admins with a user ability. Denied users and users impersonating someone else get `404`.

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/visible-for]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/visible_for.go#integrations/assistant/visible-for]{meta='title="admin/assistant.go"'}

## Providers [#providers]

Set `AI_PROVIDER` to one of these values. Without a configured provider the assistant stays off. Run `laravel halogen:doctor` to diagnose missing settings.

| Value | Settings | Default model |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL`, optional `OLLAMA_API_KEY` and `OLLAMA_URL` | Set the model. The URL defaults to `http://localhost:11434/v1`. |

### Use a compatible endpoint

For an Anthropic or OpenAI gateway, set :rust[`base_url`]:go[`BaseURL`]. For a Chat Completions endpoint, supply its URL, :rust[`api_key` and `default_model`]:go[`APIKey` and `DefaultModel`].

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-compatible-endpoint]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/endpoint/assistant.go#integrations/assistant/providers-compatible-endpoint]{meta='title="admin/assistant.go"'}

### Choose a provider per user

The callback runs for each message. :rust[Return `BoxTextProvider` when the branches use different provider types.]:go[Use `assistant.EnvironmentProvider(ctx)` to consult the environment inside the callback.]

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-for-each-user]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/peruser/assistant.go#integrations/assistant/providers-provider-for-each-user]{meta='title="admin/assistant.go"'}

### Supply a provider

:::rust
Implement `halogen::assistant::TextProvider::stream_step` and pass the provider to `Assistant::provider`. Stream `StepEvent::TextDelta` and complete `ToolCall` events before `Finish`. Check `halogen::assistant::is_failoverable` before switching providers on an initial error.
:::

:::go
Implement `TextProvider.StreamStep`. Yield `TextDelta`, complete `ToolCall` and `Usage` events as available, then `StepResponse`. Check `assistant.IsFailoverable` before switching providers on an initial error.
:::

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-of-your-own]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/paused/provider.go#integrations/assistant/providers-provider-of-your-own]{meta='title="admin/assistant.go"'}

## Share what the page shows

Open the assistant with `Cmd+J` or `Ctrl+J`. Press `Enter` to send, `Shift+Enter` for a line break or `Escape` to return to the page.

Check the chips before sending a message. Share up to ten items. The page's record, list or saved screen accompanies it by default. Turn on a selection or unsaved form explicitly.

A selection shares the first 20 records. Selecting every match shares the list instead.

The assistant reads shared records under [resource access](resource-access.md). It sees only the ID of a [saved screen](screens.md). Shared forms omit secrets, files and excluded fields.

**Accept** applies a suggestion to the form. **Accept all** skips fields edited since the suggestion arrived. Save the form to persist it.

## Approve its writes

Each write waits for **Approve** or **Decline**. The proposal names up to five records and counts the rest. Use :rust[`card_description`]:go[`CardDescription`] on a table column to distinguish similar records. Check changed values, action input and the extra inputs of a form. A change to a relationship names the record it belongs to and shows the join row values. The proposal hides a secret field's prior value.

:::go
A proposal that writes related records works its changes out in a transaction that rolls back. The hooks of the repeater, such as `AfterCreate`, run in it, and run again on approval. Send mail or call another service from `db.AfterCommit`.
:::

An action marked :rust[`undoable`]:go[`Undoable`] can offer **Undo** after approval. A soft delete can offer it when the policy permits :rust[`restore`]:go[`Restore`].

With multiple proposals, choose individually or use **Approve all** or **Decline all**. Approval runs the frozen selection once and checks authorization and versions again. Answer every proposal in a step to resume. Sending another message declines pending proposals. They expire after an hour.

## Set its limits

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/limits]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/limits.go#integrations/assistant/limits]{meta='title="admin/assistant.go"'}

A run allows eight tool calls per step and twenty overall. It has five minutes from start or approval. A later failure leaves completed writes in place.

Exceeding the message or token allowance returns `429` with `Retry-After`. The daily budget counts reported usage across panels and tenants by the panel's local date. Deleting history doesn't restore tokens. A zero budget fails the boot check.
