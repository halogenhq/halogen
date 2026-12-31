# Assistant

Add a side panel where your team asks about records in their own words and approves each change before it runs.

## Introduction

The assistant is a side panel where your team asks questions about their records in their own words. It looks up the records, and it proposes changes for the user to approve. You create it with `Assistant::new` and pass it to the panel's `assistant` method. This one belongs to a store:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen::assistant::Assistant;

use crate::models::{Conversation, User};

pub fn panel(panel: Panel<User>) -> Panel<User> {
    panel.conversations::<Conversation>().assistant(
        Assistant::new()
            .description("Ask about the orders, the customers and the catalog.")
            .suggestions(["Which orders wait to ship?", "Which products run low?"])
            .instructions(
                "An order ships once it is paid. A product runs low under ten units \
                 in stock.",
            ),
    )
}
```

Your team opens it from any page with a button in the panel or with `Cmd+J` (`Ctrl+J` on Windows and Linux). `Enter` sends a message and `Shift+Enter` starts another line. `Escape` moves the focus back to the page. On a small screen, where the assistant covers the page, `Escape` closes it.

The assistant reads only the resources you open to it, so an assistant without any can answer nothing about your records. Read [Choosing What AI Can Do](resource-access.md) to open the first ones. It works as the logged-in user, and can't see a record that the user can't see.

## Setting up the assistant

### Creating the tables

Your database keeps each user's conversations. This command writes what you need to store them:

```sh
laravel halogen:install --assistant
```

You get the models and their migrations. Run `laravel migrate`, then pass the conversation model to the panel's `conversations` method:

```rs title="src/models/conversation.rs"
use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A user's conversation with the panel's assistant, in one panel and tenant.
#[model(table = "halogen_conversations")]
#[derive(halogen::ConversationStore)]
pub struct Conversation {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    #[serde(skip)]
    pub title: Encrypted<String>,
    pub running_message_id: Option<Ulid>,
    pub last_message_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Titles and messages are encrypted in the database. Users see only their own conversations, and each panel and tenant keeps its conversations apart.

The panel doesn't start if it has an assistant and nowhere to keep conversations.

### Choosing a provider

The assistant needs a model from an AI provider. Name the provider in your `.env` file, along with its key:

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

## Choosing who may use it

By default, everyone who can open the panel can use the assistant. To limit it, pass a rule to the `visible_for` method. Here, only admins may use it:

```rs title="src/admin/mod.rs"
/// The admins ask the assistant, and the rest of the team works in the panel's pages.
fn use_assistant(user: &User) -> bool {
    user.is_admin()
}

pub fn assistant() -> Assistant<User> {
    Assistant::new().visible_for(use_assistant)
}
```

Other users don't see the assistant, and its addresses answer them with a `404`. The same happens while an admin is [signed in as another user](../users/impersonation.md).

## Customizing the assistant

### Writing the first screen

An empty conversation tells the user what they may ask. Write a line of text with the `description` method and offer some questions with `suggestions`, as the first example does.

The conversation shows the first four questions, so put those that matter most at the top.

If the questions depend on the user, pass a function to the `suggestions_with` method instead. The first four that it returns are shown:

```rs title="src/admin/assistant.rs"
pub fn assistant() -> Assistant<User> {
    Assistant::new().suggestions_with(|user: &User| {
        if user.is_admin() {
            ["How did sales go this week?", "Which products run low?"]
        } else {
            ["Which orders wait to ship?", "What did we ship today?"]
        }
    })
}
```

### Explaining your business to the model

The model doesn't know what "running low" means in your store. To explain such things, use the `instructions` method, as the first example does. The model reads your text after Halogen's own instructions.

Instructions guide the model, but they don't protect your data. To keep the assistant away from a field or an action, use [resource access](resource-access.md).

### Changing the shortcut

To open the assistant with other keys, use the `key_bindings` method. Your keys replace `Cmd+J`:

```rs title="src/admin/assistant.rs"
use halogen::assistant::Assistant;
use halogen::{Key, KeyBinding};

pub fn assistant() -> Assistant<User> {
    Assistant::new().key_bindings([KeyBinding::primary(Key::I)])
}
```

`KeyBinding::primary` stands for `Cmd` on a Mac and `Ctrl` elsewhere.

### Letting it run an action of a page or the panel

You open the actions of a resource on the [resource](resource-access.md). For an action of a page or of the whole panel, use the assistant's `action` method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource).

## Working with the assistant

### Sharing what is on the page

Above the message, the user sees what goes along with it. The record, the list or the [saved screen](assistant-screens.md) they are looking at is included, and they may remove it. A selection or an unsaved form is shared only if the user turns it on. The pages of a resource that isn't [open to AI](resource-access.md) share nothing.

A message may share up to ten items. These limits apply:

- A selection shares its first 20 records. If the user selected every match, the list is shared instead.
- A form leaves out passwords, files and the fields you [hide from AI](resource-access.md#keep-fields-from-every-ai).
- A saved screen is shared by its ID, without its contents.

The assistant can read a shared form only if you [let AI create or update](resource-access.md#letting-ai-write-records) records of that resource. It may then suggest values for the form. **Accept** fills in one of them, and **Accept all** skips the fields the user changed in the meantime. Nothing is saved until the user saves the form.

### Returning to a conversation

The user opens **Conversations** at the top of the assistant to see their earlier ones, with the last used first. Choosing one shows its messages again, with the answer that is still being written, if any.

The menu beside each conversation has **Rename** and **Delete**. Deleting asks the user first, and can't be undone.

### Asking in a discussion

If a record has a [discussion](../panels/collaboration.md#discussions), your team may mention the assistant there, and everyone who can open the record reads the answer. You choose [which columns it reads](../panels/collaboration.md#assistant).

### Approving changes

The assistant never writes by itself. It shows what it wants to do, with the values or records involved, and waits for the user to choose **Approve** or **Decline**. If there are several proposals, the user may answer each one or use **Approve all** and **Decline all**. The assistant goes on once all of them have an answer.

A proposal shows the user what would change:

- It names up to ten records and counts the rest. If your records have similar names, give a table column a `card_description`, which appears below the name.
- If a secret field changes, it shows only the value the field would get.
- If it links records, it names the record they belong to and shows the values that the link would hold.
- It shows the [extra inputs](../forms/fields.md#extra-inputs) of a form too.

When the user approves, Halogen checks their permission again. It also checks that the records haven't changed since the assistant read them, unless the resource [doesn't check versions](../resources/editing-records.md). For an action, it does this only if you [require the version](../actions/results-and-undo.md#requiring-the-version-the-user-saw).

The change then runs once, on the same records the proposal listed. A record that matches the search only later isn't included.

A proposal lapses after one hour. If the user sends another message first, the open proposals are declined.

Some changes can be taken back. The proposal says so before the user decides, and offers **Undo** afterwards. This works for an action you marked as `undoable`, and for a [soft delete](../resources/deleting-records.md) if the user may restore the record.

**Undo** stays under the step for ten minutes. Once the user takes it, the step says so, such as "Ran Approve, undone". Records that changed after the run keep their values, and the step counts the ones that were put back, such as "Ran Approve, 3 of 5 undone". The text of the earlier answer stays as it was, but the model learns of the undo with the user's next message.

### Checking what the model received

Each answer lists the steps the assistant took. The user may open a step to see what was sent to the AI provider.

A message may hold up to 10,000 characters. With each message, the model receives up to 40 of the latest messages of the conversation, starting from one that the user wrote. Older messages stay in the panel, but the model doesn't see them.

## Limiting use and cost

You may limit how much each user asks and how long an answer may take:

```rs title="src/admin/mod.rs"
use halogen::assistant::Assistant;
use laravel::rate_limit::Limit;
use laravel::time::ToSpan;

use crate::models::User;

pub fn assistant() -> Assistant<User> {
    Assistant::new()
        .rate_limit(Limit::per_minute(5))
        .daily_token_budget(200_000)
        .max_steps(6)
        .retention(30.days())
}
```

Each method replaces a default:

- `rate_limit` sets how many messages a user may send. The default is 10 per minute in each panel.
- `daily_token_budget` sets how many tokens a user may spend in a day. The default is 1,000,000.
- `max_steps` sets how many times one answer may call the model, from 1 to 50. The default is 10.
- `retention` sets how long a conversation is kept after its last message. The default is 90 days, and the `halogen:prune` command deletes the old ones.

A user who reaches a limit is told so and may ask again later. The request gets the status `429`, with the seconds to wait in `Retry-After`.

Questions in a [discussion](../panels/collaboration.md#assistant) count toward these limits too.

The daily budget counts the tokens that your provider reports, in every panel and tenant together. It starts again at midnight in the panel's time zone, and deleting a conversation doesn't give tokens back. A budget of zero isn't allowed. To let users spend as much as they like, use `without_daily_token_budget`.

Halogen checks the budget before each step, and lets a step that has started finish. A user with several answers running may therefore go over the budget by one step for each.

Two limits can't be changed. An answer may use at most 20 tools, 8 of them in one step, and it stops after five minutes. The five minutes start again when the user approves a change. Changes that already ran before the answer stopped are kept.

## Setting the provider in code

### Using a gateway

If your company sends its AI traffic through a gateway, pass a provider to the `provider` method. It replaces the one in your `.env` file:

```rs title="src/admin/assistant.rs"
use halogen::assistant::{Anthropic, Assistant};

use crate::models::User;

pub fn assistant(key: &str) -> Assistant<User> {
    Assistant::new().provider(
        Anthropic::with_api_key(key)
            .base_url("https://ai-gateway.example.com/v1")
            .default_model("claude-sonnet-5-5"),
    )
}
```

The provider has these parts:

- `Anthropic::with_api_key` takes your key. For OpenAI, use `OpenAi::with_api_key`, which has the same methods.
- `base_url` sets the address. By default, it is the address of Anthropic or OpenAI.
- `default_model` sets the model. By default, it is the one in the [table above](#providers).

### Using another service

Many services accept the same requests as OpenAI's Chat Completions. To use one, pass its address to `OpenAiCompatible::new`. If the service needs a key, set it with the `api_key` method. Name a model with `default_model`, because there is no default here:

```rs title="src/admin/assistant.rs"
use halogen::assistant::{Assistant, OpenAiCompatible};

use crate::models::User;

/// Answers on Groq's endpoint, under the key that the app keeps for it.
pub fn assistant(groq_key: &str) -> Assistant<User> {
    Assistant::new().provider(
        OpenAiCompatible::new("https://api.groq.com/openai/v1")
            .api_key(groq_key)
            .default_model("openai/gpt-oss-120b"),
    )
}
```

### Choosing a provider for each user

If different users need different models, pass a function to the `provider_with` method. It runs for every message. Here, admins use the provider in your `.env` file, and the rest of the team uses a server in the building:

```rs title="src/admin/assistant.rs"
use halogen::assistant::{Assistant, BoxTextProvider, OpenAiCompatible, Settings};

use crate::models::User;

/// The admins use the provider in the environment. The rest of the team uses the
/// store's own server, so their questions stay in the building.
pub fn assistant() -> Assistant<User> {
    Assistant::new().provider_with(async |user: &User| {
        if user.is_admin() {
            let config = laravel::config();
            return config
                .section::<Settings>()
                .provider()
                .map_err(laravel::Error::msg)?
                .ok_or_else(|| laravel::Error::msg("Set AI_PROVIDER."));
        }
        let ollama = OpenAiCompatible::new("http://ollama.internal:11434/v1")
            .default_model("llama3.3");
        Ok(BoxTextProvider::new(ollama))
    })
}
```

The function returns a `BoxTextProvider`, so each branch may use another kind of provider. `Settings::provider` returns the provider in the environment, `None` if there is none, or an error if a setting is missing.

### Writing your own provider

If none of these fits, you may write a provider yourself. Its one method receives the conversation and returns the answer piece by piece. This provider answers every message with a notice:

```rs title="src/admin/assistant.rs"
use std::future::Future;

use halogen::assistant::{
    Assistant, FinishReason, StepEvent, StepRequest, StepResponse, StepStream,
    TextProvider,
};

use crate::models::User;

/// Answers every message with a notice while the store renews its contract with
/// its AI provider.
pub struct Paused;

impl TextProvider for Paused {
    fn stream_step(
        &self,
        _request: &StepRequest,
    ) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let notice = "The assistant is paused until Monday.".to_owned();
        let events = [
            StepEvent::TextDelta {
                delta: notice.clone(),
            },
            StepEvent::Finish(StepResponse::new(FinishReason::Stop).text(notice)),
        ];
        async move {
            Ok(
                Box::pin(laravel::stream::iter(events.map(Ok::<_, laravel::Error>)))
                    as StepStream,
            )
        }
    }
}

pub fn assistant() -> Assistant<User> {
    Assistant::new().provider(Paused)
}
```

Implement `TextProvider`. Send a `StepEvent::TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `Finish` at the end.

To fall back to a second provider, call it when the first one fails to start with an error that `is_failoverable` accepts.

## Available methods

The first two are methods of the panel. The provider settings belong to a provider, and the others to the assistant.

| Option | Method | Does |
|---|---|---|
| Assistant | `Panel::assistant`, `Assistant::new` | Adds the assistant to the panel. |
| Conversations | `Panel::conversations` | Sets where conversations are kept. Required. |
| Who may use it | `visible_for` | Limits the assistant to some users. |
| First screen | `description`, `suggestions`, `suggestions_with` | Sets the text and up to four questions of an empty conversation. |
| Instructions | `instructions` | Explains your business to the model. |
| Shortcut | `key_bindings` | Replaces `Cmd+J` and `Ctrl+J`. |
| Actions | `action` | Opens an action of a page or the panel. |
| Messages | `rate_limit` | Limits the messages of each user, 10 per minute by default. |
| Tokens | `daily_token_budget`, `without_daily_token_budget` | Changes or removes the daily budget of 1,000,000 tokens. |
| Steps | `max_steps` | Limits the model calls of one answer, 10 by default. |
| History | `retention` | Sets how long conversations are kept, 90 days by default. |
| Provider | `provider`, `provider_with` | Sets the provider for everyone or for each user. |
| Providers | `Anthropic::with_api_key`, `OpenAi::with_api_key`, `OpenAiCompatible::new` | Create a provider in code. |
| Provider settings | `base_url`, `default_model`, and `api_key` for a compatible service | Set the address, the model and the key of a provider. |
| Screens | `share_screens_for`, `widget`, `widget_with` | See [Assistant Screens](assistant-screens.md). |
