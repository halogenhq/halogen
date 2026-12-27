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
  php: Halogen\Assistant\Assistant
---

## Introduction

The assistant is a side panel where your team asks questions about their records in their own words. It looks up the records, and it proposes changes for the user to approve. You create it with :rust[`Assistant::new`]:go[`assistant.New`]:php[`Assistant::make`] and pass it to the panel's :rust[`assistant`]:go[`Assistant`]:php[`assistant`] method. This one belongs to a store:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/turn-on]{meta='title="app/Providers/AdminPanelProvider.php"'}

Your team opens it from any page with a button in the panel or with `Cmd+J` (`Ctrl+J` on Windows and Linux). `Enter` sends a message and `Shift+Enter` starts another line. `Escape` moves the focus back to the page. On a small screen, where the assistant covers the page, `Escape` closes it.

The assistant reads only the resources you open to it, so an assistant without any can answer nothing about your records. Read [Choosing What AI Can Do](resource-access.md) to open the first ones. It works as the logged-in user, and can't see a record that the user can't see.

## Setting up the assistant

### Creating the tables

Your database keeps each user's conversations. :rust[This command writes what you need to store them:]:go[This command writes what you need to store them:]:php[The assistant talks to the model through [Laravel's AI SDK](https://laravel.com/docs/13.x/ai-sdk). Install it, then add the tables:]

::::rust
```sh
laravel halogen:install --assistant
```

You get the models and their migrations. Run `laravel migrate`, then pass the conversation model to the panel's `conversations` method:
::::

::::go
```sh
laravel halogen:install --assistant
```

You get the migrations. Run `laravel migrate`, then create the store with the name of its table and pass it to the panel's `Conversations` method:
::::

::::php
```sh
composer require laravel/ai
php artisan vendor:publish --tag=halogen-assistant-migrations
php artisan migrate
```

The panel finds the tables by itself. If you don't have a panel yet, `php artisan halogen:install --assistant` writes one with its assistant and the migration.
::::

::include[../../rust/examples/shop/src/models/conversation.rs#integrations/assistant/conversation-model]{meta='title="src/models/conversation.rs"'}

::include[../../go/examples/shop/admin/conversations.go#integrations/assistant/conversation-model]{meta='title="admin/conversations.go"'}

Titles and messages are encrypted in the database. Users see only their own conversations, and each panel and tenant keeps its conversations apart.

:rust[The panel doesn't start if it has an assistant and nowhere to keep conversations.]:go[The panel doesn't start if it has an assistant and nowhere to keep conversations.]:php[If a table is missing, `php artisan halogen:doctor` says so.]

### Choosing a provider [#providers]

The assistant needs a model from an AI provider. :rust[Name the provider in your `.env` file, along with its key:]:go[Name the provider in your `.env` file, along with its key:]:php[Name one of the providers in `config/ai.php` with the `provider` method, as the first example does, and put its key in your `.env` file:]

::::rust
```ini {title=".env"}
AI_PROVIDER=anthropic
ANTHROPIC_API_KEY=your-key
```

You may name one of these providers:

| `AI_PROVIDER` | You must set | You may set | Default model |
|---|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | `OLLAMA_API_KEY`, `OLLAMA_URL` | None |

Ollama runs a model on your own server. By default, its address is `http://localhost:11434/v1`. With less than 24 GB of video memory, Ollama gives a model a context of 4,000 tokens, and the assistant's instructions and tools fill more than half of it, so set `OLLAMA_CONTEXT_LENGTH` to `64000`, or to as much as your server can hold.

Until you set up a provider, the assistant doesn't appear in the panel. If you can't see why, check first that `AI_PROVIDER` is set. Without it, the assistant is off on purpose. If it is set, run `laravel halogen:doctor`, which names the setting that is missing.

You may also [set the provider in code](#setting-the-provider-in-code).

Laravel's own AI features read `AI_PROVIDER` too, and support more names, such as `gemini` and `laravel-cloud`. With one of those, the assistant stays off. If your application needs that name in its `.env` file, set the assistant's provider in code.
::::

::::go
```ini {title=".env"}
AI_PROVIDER=anthropic
ANTHROPIC_API_KEY=your-key
```

You may name one of these providers:

| `AI_PROVIDER` | You must set | You may set | Default model |
|---|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | `OLLAMA_API_KEY`, `OLLAMA_URL` | None |

Ollama runs a model on your own server. By default, its address is `http://localhost:11434/v1`. With less than 24 GB of video memory, Ollama gives a model a context of 4,000 tokens, and the assistant's instructions and tools fill more than half of it, so set `OLLAMA_CONTEXT_LENGTH` to `64000`, or to as much as your server can hold.

Until you set up a provider, the assistant doesn't appear in the panel. If you can't see why, check first that `AI_PROVIDER` is set. Without it, the assistant is off on purpose. If it is set, run `laravel halogen:doctor`, which names the setting that is missing.

You may also [set the provider in code](#setting-the-provider-in-code).

Laravel's own AI features read `AI_PROVIDER` too, and support more names, such as `gemini` and `laravel-cloud`. With one of those, the assistant stays off. If your application needs that name in its `.env` file, set the assistant's provider in code.
::::

::::php
```ini {title=".env"}
ANTHROPIC_API_KEY=your-key
```

The assistant works with these drivers:

| Driver | You must set | Default model |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `gpt-6.2-sol` |
| `openai-compatible` | An address and a model in `config/ai.php` | None |

To use another model, pass its name as the second argument, as in `provider('anthropic', 'claude-haiku-5-5')`. For Ollama, add an `openai-compatible` provider with the address `http://localhost:11434/v1`. With less than 24 GB of video memory, Ollama gives a model a context of 4,000 tokens, and the assistant's instructions and tools fill more than half of it, so set `OLLAMA_CONTEXT_LENGTH` to `64000`, or to as much as your server can hold.

Until the provider has a key, the assistant doesn't appear in the panel. If you can't see why, run `php artisan halogen:doctor`, which names what is missing. If `config/ai.php` doesn't have the provider, or if the provider has another driver of Laravel's, such as `gemini`, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

To turn the assistant on in some environments only, pass a value from your configuration. With `null`, it is off.
::::

## Choosing who may use it

By default, everyone who can open the panel can use the assistant. To limit it, pass :rust[a rule]:go[a rule]:php[the name of a [gate](https://laravel.com/docs/13.x/authorization#gates)] to the :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] method. Here, only admins may use it:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/visible-for]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/visible_for.go#integrations/assistant/visible-for]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/visible-for]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/AppServiceProvider.php#integrations/assistant/visible-for]{meta='title="app/Providers/AppServiceProvider.php"'}

Other users don't see the assistant, and its addresses answer them with a `404`. The same happens while an admin is [signed in as another user](../users/impersonation.md).

## Customizing the assistant

### Writing the first screen

An empty conversation tells the user what they may ask. Write a line of text with the :rust[`description`]:go[`Description`]:php[`description`] method and offer some questions with :rust[`suggestions`]:go[`Suggestions`]:php[`suggestions`], as the first example does.

You may offer up to four questions. With more than four, :rust[the panel doesn't start]:go[the panel doesn't start]:php[`suggestions` throws an exception].

If the questions depend on the user, pass a function to the :rust[`suggestions_with`]:go[`SuggestionsFunc`]:php[`suggestionsUsing`] method instead. Only the first four it returns are shown:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/suggestions-with]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/suggestions.go#integrations/assistant/suggestions-with]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/suggestions-with]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Explaining your business to the model

The model doesn't know what "running low" means in your store. To explain such things, use the :rust[`instructions`]:go[`Instructions`]:php[`instructions`] method, as the first example does. The model reads your text after Halogen's own instructions.

Instructions guide the model, but they don't protect your data. To keep the assistant away from a field or an action, use [resource access](resource-access.md).

### Changing the shortcut

To open the assistant with other keys, use the :rust[`key_bindings`]:go[`KeyBindings`]:php[`keyBindings`] method. Your keys replace `Cmd+J`:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/key-bindings]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/key_bindings.go#integrations/assistant/key-bindings]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/key-bindings]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`KeyBinding::primary` stands]:go[`mod` stands]:php[`mod` stands] for `Cmd` on a Mac and `Ctrl` elsewhere.

### Letting it run an action of a page or the panel

You open the actions of a resource on the [resource](resource-access.md). For an action of a page or of the whole panel, use the assistant's :rust[`action`]:go[`Action`]:php[`action`] method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource).

## Working with the assistant

### Sharing what is on the page

Above the message, the user sees what goes along with it. The record, the list or the [saved screen](assistant-screens.md) they are looking at is included, and they may remove it. A selection or an unsaved form is shared only if the user turns it on. The pages of a resource that isn't [open to AI](resource-access.md) share nothing.

A message may share up to ten items. These limits apply:

- A selection shares its first 20 records. If the user selected every match, the list is shared instead.
- A form leaves out passwords, files and the fields you [hide from AI](resource-access.md#keep-fields-from-every-ai).
- A saved screen is shared by its ID, without its contents.

:::php
Each item may hold up to 256 KB, and a selection may name up to 1,000 records. A larger one is refused before the model sees it.
:::

The assistant can read a shared form only if you [let AI create or update](resource-access.md#letting-ai-write-records) records of that resource. It may then suggest values for the form. **Accept** fills in one of them, and **Accept all** skips the fields the user changed in the meantime. Nothing is saved until the user saves the form.

### Returning to a conversation

The user opens **Conversations** at the top of the assistant to see their earlier ones, with the last used first. Choosing one shows its messages again, with the answer that is still being written, if any.

The menu beside each conversation has **Rename** and **Delete**. Deleting asks the user first, and can't be undone.

### Asking in a discussion

If a record has a [discussion](../panels/collaboration.md#discussions), your team may mention the assistant there, and everyone who can open the record reads the answer. You choose [which columns it reads](../panels/collaboration.md#assistant).

### Approving changes

The assistant never writes by itself. It shows what it wants to do, with the values or records involved, and waits for the user to choose **Approve** or **Decline**. If there are several proposals, the user may answer each one or use **Approve all** and **Decline all**. The assistant goes on once all of them have an answer.

A proposal shows the user what would change:

- It names up to ten records and counts the rest. If your records have similar names, give a table column a :rust[`card_description`]:go[`CardDescription`]:php[`cardDescription`], which appears below the name.
- If a secret field changes, it shows only the value the field would get.
- If it links records, it names the record they belong to and shows the values that the link would hold.
- It shows the [extra inputs](../forms/fields.md#extra-inputs) of a form too.

:::php
If a save deletes or detaches related records, the proposal says how many, such as "Delete 3 slots".
:::

:::go
To show the changes of related records, Halogen saves them in a transaction and rolls it back. The hooks of the repeater, such as `AfterCreate`, run at that moment, and again when the user approves. If a hook sends an email or calls another service, do that in `db.AfterCommit`.
:::

When the user approves, Halogen checks their permission again. It also checks that the records haven't changed since the assistant read them, unless the resource [doesn't check versions](../resources/editing-records.md). For an action, it does this only if you [require the version](../actions/results-and-undo.md#requiring-the-version-the-user-saw).

The change then runs once, on the same records the proposal listed. A record that matches the search only later isn't included.

A proposal lapses after one hour. If the user sends another message first, the open proposals are declined.

Some changes can be taken back. The proposal says so before the user decides, and offers **Undo** afterwards. This works for an action you marked as :rust[`undoable`]:go[`Undoable`]:php[`undoable`], and for a [soft delete](../resources/deleting-records.md) if the user may restore the record.

**Undo** stays under the step for ten minutes. Once the user takes it, the step says so, such as "Ran Approve, undone". Records that changed after the run keep their values, and the step counts the ones that were put back, such as "Ran Approve, 3 of 5 undone". The text of the earlier answer stays as it was, but the model learns of the undo with the user's next message.

### Checking what the model received

Each answer lists the steps the assistant took. The user may open a step to see what was sent to the AI provider.

A message may hold up to 10,000 characters. With each message, the model receives up to 40 of the latest messages of the conversation, starting from one that the user wrote. Older messages stay in the panel, but the model doesn't see them.

## Limiting use and cost

You may limit how much each user asks and how long an answer may take:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/limits]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/admin/limits.go#integrations/assistant/limits]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/limits]{meta='title="app/Providers/AdminPanelProvider.php"'}

Each method replaces a default:

- :rust[`rate_limit`]:go[`RateLimit`]:php[`rateLimit`] sets how many messages a user may send. The default is 10 per minute in each panel.
- :rust[`daily_token_budget`]:go[`DailyTokenBudget`]:php[`dailyTokenBudget`] sets how many tokens a user may spend in a day. The default is 1,000,000.
- :rust[`max_steps`]:go[`MaxSteps`]:php[`maxSteps`] sets how many times one answer may call the model, from 1 to 50. The default is 10.
- :rust[`retention`]:go[`Retention`]:php[`retention`] sets how long a conversation is kept after its last message. The default is 90 days, and the `halogen:prune` command deletes the old ones.

A user who reaches a limit is told so and may ask again later. The request gets the status `429`, with the seconds to wait in `Retry-After`.

Questions in a [discussion](../panels/collaboration.md#assistant) count toward these limits too.

The daily budget counts the tokens that your provider reports, in every panel and tenant together. It starts again at midnight in the panel's time zone, and deleting a conversation doesn't give tokens back. A budget of zero isn't allowed. To let users spend as much as they like, use :rust[`without_daily_token_budget`]:go[`WithoutDailyTokenBudget`]:php[`withoutDailyTokenBudget`].

Halogen checks the budget before each step, and lets a step that has started finish. A user with several answers running may therefore go over the budget by one step for each.

:::php
Panels whose guards use different user providers have separate budgets, because their users are different people.

To keep conversations for good, use `withoutRetention`.
:::

Two limits can't be changed. An answer may use at most 20 tools, 8 of them in one step, and it stops after five minutes. The five minutes start again when the user approves a change. Changes that already ran before the answer stopped are kept.

:::php
An answer runs in the request that asked for it, and keeps a PHP worker busy until it ends, even if the user leaves the page. A page that is opened while an answer runs keeps a second worker busy to follow it. Each user may have three answers running and five pages following at the same time.

Set the time limit of your web server and PHP-FPM, such as `request_terminate_timeout`, above five minutes. Otherwise they may cut a long answer short.
:::

## Setting the provider in code

### Using a gateway

If your company sends its AI traffic through a gateway, :rust[pass a provider to the `provider` method. It replaces the one in your `.env` file:]:go[pass a provider to the `Provider` method. It replaces the one in your `.env` file:]:php[change the address of the provider in `config/ai.php`. If the file doesn't exist, `php artisan vendor:publish --provider="Laravel\Ai\AiServiceProvider"` writes it:]

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/gateway]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/gateway/assistant.go#integrations/assistant/gateway]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/config/ai.php#integrations/assistant/gateway]{meta='title="config/ai.php"'}

:::rust
The provider has these parts:

- `Anthropic::with_api_key` takes your key. For OpenAI, use `OpenAi::with_api_key`, which has the same methods.
- `base_url` sets the address. By default, it is the address of Anthropic or OpenAI.
- `default_model` sets the model. By default, it is the one in the [table above](#providers).
:::

:::go
The provider has these parts:

- `assistant.NewAnthropic` takes your key. For OpenAI, use `assistant.NewOpenAI`, which has the same methods.
- `BaseURL` sets the address. By default, it is the address of Anthropic or OpenAI.
- `DefaultModel` sets the model. By default, it is the one in the [table above](#providers).
:::

:::php
The provider has these parts:

- `key` is your key. For OpenAI, the `openai` provider takes the same settings.
- `url` sets the address. By default, it is the address of Anthropic or OpenAI.
- `models` sets the model. By default, it is the one in the [table above](#providers).
:::

### Using another service

Many services accept the same requests as OpenAI's Chat Completions. :rust[To use one, pass its address to `OpenAiCompatible::new`. If the service needs a key, set it with the `api_key` method. Name a model with `default_model`, because there is no default here:]:go[To use one, pass its address to `assistant.NewOpenAICompatible`. If the service needs a key, set it with the `APIKey` method. Name a model with `DefaultModel`, because there is no default here:]:php[To use one, add a provider with the `openai-compatible` driver to `config/ai.php`. Name a model, because there is no default here. Then pass the provider's name to `provider`, as in `provider('groq-chat')`:]

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-compatible-endpoint]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/endpoint/assistant.go#integrations/assistant/providers-compatible-endpoint]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/config/ai.php#integrations/assistant/providers-compatible-endpoint]{meta='title="config/ai.php"'}

### Choosing a provider for each user

If different users need different models, pass a function to the :rust[`provider_with`]:go[`ProviderFunc`]:php[`providerUsing`] method. It runs for every message. Here, admins use :rust[the provider in your `.env` file]:go[the provider in your `.env` file]:php[Anthropic], and the rest of the team uses a server in the building:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-for-each-user]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/peruser/assistant.go#integrations/assistant/providers-provider-for-each-user]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Snippets.php#integrations/assistant/providers-provider-for-each-user]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
The function returns a `BoxTextProvider`, so each branch may use another kind of provider. `Settings::provider` returns the provider in the environment, `None` if there is none, or an error if a setting is missing.
:::

:::go
`assistant.EnvironmentProvider` returns the provider in the environment, or `nil` if there is none or a setting is missing.
:::

:::php
`Ai::textProvider` returns a provider of `config/ai.php` by its name. If each tenant has a key of its own, build the provider with `Ai::build`. To turn the assistant off for a user, return `null`. This is the server in the building:
:::

::include[../../php/examples/shop/docs/app/Integrations/Assistant/config/ai.php#integrations/assistant/providers-provider-for-each-user]{meta='title="config/ai.php"'}

### Writing your own provider

If none of these fits, you may write :rust[a provider yourself. Its one method receives]:go[a provider yourself. Its one method receives]:php[a gateway for Laravel's AI SDK. The assistant calls its `generateStreamStep` method, which receives] the conversation and returns the answer piece by piece. This provider answers every message with a notice:

::include[../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/providers-provider-of-your-own]{meta='title="src/admin/assistant.rs"'}

::include[../../go/examples/shop/docs/integrations/assistant/paused/provider.go#integrations/assistant/providers-provider-of-your-own]{meta='title="admin/assistant.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/Paused.php#integrations/assistant/providers-provider-of-your-own]{meta='title="app/Ai/Paused.php"'}

:::rust
Implement `TextProvider`. Send a `StepEvent::TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `Finish` at the end.

To fall back to a second provider, call it when the first one fails to start with an error that `is_failoverable` accepts.
:::

:::go
Implement `TextProvider`. Send a `TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `StepResponse` at the end.

To fall back to a second provider, call it when the first one fails to start with an error that `assistant.IsFailoverable` accepts.
:::

:::php
Implement `StepTextGateway`. Yield a `TextDelta` for each piece of text, then return a `StepResponse` with the whole text, the tool calls and the tokens. Then register the gateway as a driver in a service provider, which `php artisan make:provider PausedServiceProvider` creates. Add a provider with this driver to `config/ai.php`:
:::

::include[../../php/examples/shop/docs/app/Integrations/Assistant/PausedServiceProvider.php#integrations/assistant/providers-provider-of-your-own]{meta='title="app/Providers/PausedServiceProvider.php"'}

::include[../../php/examples/shop/docs/app/Integrations/Assistant/config/ai.php#integrations/assistant/providers-provider-of-your-own]{meta='title="config/ai.php"'}

:::php
To use it, name it with `provider('paused')`.
:::

## Available methods

:rust[The first two are methods of the panel.]:go[The first two are methods of the panel.]:php[The first is a method of the panel.] :rust[The provider settings belong to a provider, and the others to the assistant.]:go[The provider settings belong to a provider, and the others to the assistant.]:php[The others belong to the assistant.]

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Assistant | `Panel::assistant`, `Assistant::new` | `Panel.Assistant`, `assistant.New` | `Panel::assistant`, `Assistant::make` | Adds the assistant to the panel. |
| Conversations | `Panel::conversations` | `Panel.Conversations`, `assistant.NewConversations` |  | Sets where conversations are kept. Required. |
| Who may use it | `visible_for` | `VisibleFor` | `visibleFor` | Limits the assistant to some users. |
| First screen | `description`, `suggestions`, `suggestions_with` | `Description`, `Suggestions`, `SuggestionsFunc` | `description`, `suggestions`, `suggestionsUsing` | Sets the text and up to four questions of an empty conversation. |
| Instructions | `instructions` | `Instructions` | `instructions` | Explains your business to the model. |
| Shortcut | `key_bindings` | `KeyBindings` | `keyBindings` | Replaces `Cmd+J` and `Ctrl+J`. |
| Actions | `action` | `Action` | `action` | Opens an action of a page or the panel. |
| Messages | `rate_limit` | `RateLimit` | `rateLimit` | Limits the messages of each user, 10 per minute by default. |
| Tokens | `daily_token_budget`, `without_daily_token_budget` | `DailyTokenBudget`, `WithoutDailyTokenBudget` | `dailyTokenBudget`, `withoutDailyTokenBudget` | Changes or removes the daily budget of 1,000,000 tokens. |
| Steps | `max_steps` | `MaxSteps` | `maxSteps` | Limits the model calls of one answer, 10 by default. |
| History | `retention` | `Retention` | `retention`, `withoutRetention` | Sets how long conversations are kept, 90 days by default. |
| Provider | `provider`, `provider_with` | `Provider`, `ProviderFunc` | `provider`, `providerUsing` | Sets the provider for everyone or for each user. |
| Providers | `Anthropic::with_api_key`, `OpenAi::with_api_key`, `OpenAiCompatible::new` | `NewAnthropic`, `NewOpenAI`, `NewOpenAICompatible` |  | Create a provider in code. |
| Provider settings | `base_url`, `default_model`, and `api_key` for a compatible service | `BaseURL`, `DefaultModel`, and `APIKey` for a compatible service |  | Set the address, the model and the key of a provider. |
| Screens | `share_screens_for`, `widget`, `widget_with` | `ShareScreensFor`, `Widgets` | `shareScreensFor`, `widget` | See [Assistant Screens](assistant-screens.md). |
