---
title: Assistant
description: Add a side panel where your team asks about records in their own words and approves each change before it runs.
type: how-to
related:
  - ai-and-api/resource-access
  - ai-and-api/assistant-screens
  - shared/assistant-protocol
  - testing/plugins-and-apis
prerequisites:
  - ai-and-api/index
api:
  rust: halogen::assistant::Assistant
  go: halogenhq.dev/halogen/assistant.Assistant
---

## Introduction

The assistant is a side panel where your team asks questions about their records. Your team can ask in their own words. The assistant looks up the records and proposes changes for the user to approve. You create it with :rust[`Assistant::new`]:go[`assistant.New`] and pass it to the panel's :rust[`assistant`]:go[`Assistant`] method. This one belongs to a store:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

Your team opens it from any page with a button in the panel or with `Cmd+J` (`Ctrl+J` on Windows and Linux). `Enter` sends a message and `Shift+Enter` starts another line. `Escape` moves the focus back to the page, or closes the assistant on a small screen, where it covers the page.

The assistant works as the logged-in user. It can't see a record that the user can't see. You also decide what it may do on each resource, so read [Choosing What AI Can Do](resource-access.md) before you turn it on.

## Setting up the assistant

### Creating the tables

Each user's conversations are kept in your database. This command writes what you need to store them:

```sh
laravel halogen:install --assistant
```

:::rust
It writes the models and their migrations. Run `laravel migrate`, then pass the conversation model to the panel's `conversations` method:
:::

:::go
It writes the migrations. Add the lines it prints to `All` in `database/migrations/migrations.go` and run `laravel migrate`. Then create the store with the name of its table and pass it to the panel's `Conversations` method:
:::

::include[../../rust/examples/shop/src/models/conversation.rs#integrations/assistant/conversation-model]{meta='title="src/models/conversation.rs"'}

::include[../../go/examples/shop/admin/conversations.go#integrations/assistant/conversation-model]{meta='title="admin/conversations.go"'}

Titles and messages are encrypted in the database. Users only see their own conversations, and each panel and tenant keeps its conversations apart.

The panel doesn't start if it has an assistant and nowhere to keep conversations.

### Choosing a provider [#providers]

The assistant needs a model from an AI provider. Name the provider in your `.env` file, along with its key:

```ini {title=".env"}
AI_PROVIDER=anthropic
ANTHROPIC_API_KEY=your-key
```

These are the providers you may name:

| `AI_PROVIDER` | You must set | You may set | Default model |
|---|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | `OLLAMA_API_KEY`, `OLLAMA_URL` | None |

Ollama runs a model on your own server. Its address is `http://localhost:11434/v1` unless you set another one.

Until a provider is set up, the assistant doesn't appear in the panel. If you can't see why, check first that `AI_PROVIDER` is set. Without it, the assistant is off on purpose. If it is set, run `laravel halogen:doctor`, which names the setting that is missing.

You may also [set the provider in code](#setting-the-provider-in-code).

Laravel's own AI features read `AI_PROVIDER` too, and support more names, such as `gemini` and `laravel-cloud`. With one of those, the assistant stays off. If your application needs it, keep the name in your `.env` file and set the assistant's provider in code.

## Choosing who may use it

By default, everyone who can open the panel can use the assistant. To limit it, pass a rule to the :rust[`visible_for`]:go[`VisibleFor`] method. Here, only admins may use it:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/visible-for]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/visible_for.go#integrations/assistant/visible-for]{meta='title="admin/assistant.go"'}

Other users don't see the assistant, and its addresses answer them with a `404`. The same happens while an admin is [signed in as another user](../users/impersonation.md).

## Customizing the assistant

### Writing the first screen

An empty conversation tells the user what they may ask. You may write a line of text with the :rust[`description`]:go[`Description`] method and offer some questions with :rust[`suggestions`]:go[`Suggestions`], as the first example does.

You may offer up to four questions. With more than four, the panel doesn't start.

If the questions depend on the user, pass a function to the :rust[`suggestions_with`]:go[`SuggestionsFunc`] method instead. Only the first four it returns are shown:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/suggestions-with]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/suggestions.go#integrations/assistant/suggestions-with]{meta='title="admin/assistant.go"'}

### Explaining your business to the model

The model doesn't know what "running low" means in your store. You may explain such things with the :rust[`instructions`]:go[`Instructions`] method, as the first example does. The model reads them before every message, after Halogen's own instructions.

Instructions guide the model, but they don't protect your data. To keep the assistant away from a field or an action, use [resource access](resource-access.md).

### Changing the shortcut

To open the assistant with other keys, use the :rust[`key_bindings`]:go[`KeyBindings`] method. Your keys replace `Cmd+J`:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/key-bindings]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/key_bindings.go#integrations/assistant/key-bindings]{meta='title="admin/assistant.go"'}

:rust[`KeyBinding::primary` stands]:go[`mod` stands] for `Cmd` on a Mac and `Ctrl` elsewhere.

### Letting it run an action of a page or the panel

The actions of a resource are opened on the [resource](resource-access.md). For an action of a page or of the whole panel, use the assistant's :rust[`action`]:go[`Action`] method. You may see an example under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource).

## Working with the assistant

### Sharing what is on the page

Above the message, the user sees what goes along with it. The record, the list or the [saved screen](assistant-screens.md) they are looking at is included, and they may remove it. A selection or an unsaved form is only shared if the user turns it on.

A message may share up to ten items. These limits apply:

- A selection shares its first 20 records. If the user selected every match, the list is shared instead.
- A form leaves out passwords, files and the fields you [hide from AI](resource-access.md#keep-fields-from-every-ai).
- A saved screen is shared by its ID, without its contents.

To share a form, you must also [let AI create or update](resource-access.md#letting-ai-write-records) records of that resource. Otherwise the assistant can't read the form. With a shared form, the assistant may suggest values for it. **Accept** fills in one of them, and **Accept all** skips the fields the user changed in the meantime. Nothing is saved until the user saves the form.

### Approving changes

The assistant never writes by itself. It shows what it wants to do, with the values or records involved, and waits for the user to choose **Approve** or **Decline**. If there are several proposals, the user may answer each one or use **Approve all** and **Decline all**. The assistant goes on once all of them have an answer.

A proposal names up to ten records and counts the rest. If your records have similar names, give a table column a :rust[`card_description`]:go[`CardDescription`], which appears below the name. If a secret field changes, the proposal shows only the value it would get.

A proposal that links records also names the record they belong to, and shows the values that the link would hold. It shows the [extra inputs](../forms/fields.md#extra-inputs) of a form too.

:::go
To show the changes of related records, Halogen saves them in a transaction and rolls it back. The hooks of the repeater, such as `AfterCreate`, run at that moment, and again when the user approves. If a hook sends an email or calls another service, do that in `db.AfterCommit`.
:::

When the user approves, Halogen checks their permission again. It also checks that the records haven't changed since the assistant read them. The change then runs once, on the same records the proposal listed. A record that matches the search only later isn't included.

Some changes can be taken back. The proposal says so before the user decides, and offers **Undo** afterwards. This works for an action you marked as :rust[`undoable`]:go[`Undoable`], and for a [soft delete](../resources/deleting-records.md) if the user may restore the record.

**Undo** stays under the step for ten minutes. Once the user takes it, the step says so, such as "Ran Approve, undone". If some records changed after the run, they keep their values, and the step counts the ones that were put back, such as "Ran Approve, 3 of 5 undone". The conversation keeps this, and the model reads it with the user's next message. The text of the earlier answer stays as it was.

A proposal lapses after one hour. If the user sends another message first, the open proposals are declined.

### Checking what the model received

Each answer lists the steps the assistant took. The user may open a step to see what was sent to the AI provider.

A message may hold up to 10,000 characters. With each message, the model receives up to 40 of the latest messages of the conversation, starting from one that the user wrote. Older messages stay in the panel, but the model doesn't see them.

## Limiting use and cost

You may limit how much each user asks and how long an answer may take:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/limits]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/limits.go#integrations/assistant/limits]{meta='title="admin/assistant.go"'}

Each method replaces a default:

- :rust[`rate_limit`]:go[`RateLimit`] sets how many messages a user may send. The default is 10 per minute in each panel.
- :rust[`daily_token_budget`]:go[`DailyTokenBudget`] sets how many tokens a user may spend in a day. The default is 1,000,000.
- :rust[`max_steps`]:go[`MaxSteps`] sets how many times one answer may call the model, from 1 to 50. The default is 10.
- :rust[`retention`]:go[`Retention`] sets how long a conversation is kept after its last message. The default is 90 days, and the `halogen:prune` command deletes the old ones.

The daily budget covers every panel and tenant together. It starts again at midnight in the panel's time zone, and deleting a conversation doesn't give tokens back. A budget of zero isn't allowed. To let users spend as much as they like, use :rust[`without_daily_token_budget`]:go[`WithoutDailyTokenBudget`].

The budget counts the tokens that your provider reports. A user who reaches a limit is told so and may ask again later. The request gets the status `429`, with the seconds to wait in `Retry-After`.

Two limits can't be changed. An answer may use at most 20 tools, 8 of them in one step, and it stops after five minutes. The five minutes start again when the user approves a change. Changes that already ran before it stopped are kept.

## Setting the provider in code

### Using a gateway

If your company sends its AI traffic through a gateway, pass a provider to the :rust[`provider`]:go[`Provider`] method. It replaces the one in your `.env` file:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/gateway]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/gateway/assistant.go#integrations/assistant/gateway]{meta='title="admin/assistant.go"'}

The provider has these parts:

- :rust[`Anthropic::with_api_key`]:go[`assistant.NewAnthropic`] takes your key. For OpenAI, use :rust[`OpenAi::with_api_key`]:go[`assistant.NewOpenAI`], which has the same methods.
- :rust[`base_url`]:go[`BaseURL`] sets the address. By default, it is the address of Anthropic or OpenAI.
- :rust[`default_model`]:go[`DefaultModel`] sets the model. By default, it is the one in the [table above](#providers).

### Using another service

Many services accept the same requests as OpenAI's Chat Completions. To use one, pass its address to :rust[`OpenAiCompatible::new`]:go[`assistant.NewOpenAICompatible`]. The :rust[`api_key`]:go[`APIKey`] method sets the key, if the service needs one. You must name a model with :rust[`default_model`]:go[`DefaultModel`], because there is no default here:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-compatible-endpoint]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/endpoint/assistant.go#integrations/assistant/providers-compatible-endpoint]{meta='title="admin/assistant.go"'}

### Choosing a provider for each user

If different users need different models, pass a function to the :rust[`provider_with`]:go[`ProviderFunc`] method. It runs for every message. Here, admins use the provider in your `.env` file, and the rest of the team uses a server in the building:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-for-each-user]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/peruser/assistant.go#integrations/assistant/providers-provider-for-each-user]{meta='title="admin/assistant.go"'}

:::rust
The function returns a `BoxTextProvider`, so each branch may use another kind of provider. `Settings::provider` returns the provider in the environment, `None` if there is none, or an error if a setting is missing.
:::

:::go
`assistant.EnvironmentProvider` returns the provider in the environment, or `nil` if there is none or a setting is missing.
:::

### Writing your own provider

If none of these fits, you may write a provider yourself. Its one method receives the conversation and returns the answer piece by piece. This provider answers every message with a notice:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-of-your-own]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/paused/provider.go#integrations/assistant/providers-provider-of-your-own]{meta='title="admin/assistant.go"'}

:::rust
Implement `TextProvider`. Send a `StepEvent::TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `Finish` at the end. To fall back to a second provider, call it when the first one fails to start with an error that `is_failoverable` accepts.
:::

:::go
Implement `TextProvider`. Send a `TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `StepResponse` at the end. To fall back to a second provider, call it when the first one fails to start with an error that `assistant.IsFailoverable` accepts.
:::

## Available methods

The first two are methods of the panel. The provider settings belong to a provider, and the others to the assistant.

| Option | Rust | Go | Does |
|---|---|---|---|
| Assistant | `Panel::assistant`, `Assistant::new` | `Panel.Assistant`, `assistant.New` | Adds the assistant to the panel. |
| Conversations | `Panel::conversations` | `Panel.Conversations`, `assistant.NewConversations` | Sets where conversations are kept. Required. |
| Who may use it | `visible_for` | `VisibleFor` | Limits the assistant to some users. |
| First screen | `description`, `suggestions`, `suggestions_with` | `Description`, `Suggestions`, `SuggestionsFunc` | Sets the text and up to four questions of an empty conversation. |
| Instructions | `instructions` | `Instructions` | Explains your business to the model. |
| Shortcut | `key_bindings` | `KeyBindings` | Replaces `Cmd+J` and `Ctrl+J`. |
| Actions | `action` | `Action` | Opens an action of a page or the panel. |
| Messages | `rate_limit` | `RateLimit` | Limits the messages of each user, 10 per minute by default. |
| Tokens | `daily_token_budget`, `without_daily_token_budget` | `DailyTokenBudget`, `WithoutDailyTokenBudget` | Changes or removes the daily budget of 1,000,000 tokens. |
| Steps | `max_steps` | `MaxSteps` | Limits the model calls of one answer, 10 by default. |
| History | `retention` | `Retention` | Sets how long conversations are kept, 90 days by default. |
| Provider | `provider`, `provider_with` | `Provider`, `ProviderFunc` | Sets the provider for everyone or for each user. |
| Providers | `Anthropic::with_api_key`, `OpenAi::with_api_key`, `OpenAiCompatible::new` | `NewAnthropic`, `NewOpenAI`, `NewOpenAICompatible` | Create a provider in code. |
| Provider settings | `base_url`, `default_model`, and `api_key` for a compatible service | `BaseURL`, `DefaultModel`, and `APIKey` for a compatible service | Set the address, the model and the key of a provider. |
| Screens | `share_screens_for`, `widget`, `widget_with` | `ShareScreensFor`, `Widgets` | See [Assistant Screens](assistant-screens.md). |
