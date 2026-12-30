# Assistant

Add a side panel where your team asks about records in their own words and approves each change before it runs.

## Introduction

The assistant is a side panel where your team asks questions about their records in their own words. It looks up the records, and it proposes changes for the user to approve. You create it with `assistant.New` and pass it to the panel's `Assistant` method. This one belongs to a store:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// WithAssistant turns the assistant on for the team, in the store's words.
func WithAssistant(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Conversations(Conversations).Assistant(assistant.New().
		Description("Ask about the orders, the customers and the catalog.").
		Suggestions("Which orders wait to ship?", "Which products run low?").
		Instructions("An order ships once it is paid. A product runs low under ten units in stock."))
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

You get the migrations. Run `laravel migrate`, then create the store with the name of its table and pass it to the panel's `Conversations` method:

```go title="admin/conversations.go"
import "halogenhq.dev/halogen/assistant"

// Conversations keeps the team's conversations with the panel's assistant
// in the halogen_conversations and halogen_conversation_messages tables,
// encrypted, and the tokens that their steps spent in
// halogen_conversation_tokens.
var Conversations = assistant.NewConversations("halogen_conversations")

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

By default, everyone who can open the panel can use the assistant. To limit it, pass a rule to the `VisibleFor` method. Here, only admins may use it:

```go title="admin/assistant.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// UseAssistant lets the admins ask the assistant, and the rest of the team
// works in the panel's pages.
func UseAssistant() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin asks the assistant.")
	}
}

// AdminsAssistant is the assistant that the admins alone open.
func AdminsAssistant() *assistant.Assistant {
	return assistant.New().VisibleFor(UseAssistant)
}

```

Other users don't see the assistant, and its addresses answer them with a `404`. The same happens while an admin is [signed in as another user](../users/impersonation.md).

## Customizing the assistant

### Writing the first screen

An empty conversation tells the user what they may ask. Write a line of text with the `Description` method and offer some questions with `Suggestions`, as the first example does.

The conversation shows the first four questions, so put those that matter most at the top.

If the questions depend on the user, pass a function to the `SuggestionsFunc` method instead. The first four that it returns are shown:

```go title="admin/assistant.go"

// AssistantForEachRole starts an admin and the rest of the team with questions of their own.
func AssistantForEachRole() *assistant.Assistant {
	return assistant.New().SuggestionsFunc(func(user *models.User) []string {
		if user.Role == models.RoleAdmin {
			return []string{"How did sales go this week?", "Which products run low?"}
		}

		return []string{"Which orders wait to ship?", "What did we ship today?"}
	})
}

```

### Explaining your business to the model

The model doesn't know what "running low" means in your store. To explain such things, use the `Instructions` method, as the first example does. The model reads your text after Halogen's own instructions.

Instructions guide the model, but they don't protect your data. To keep the assistant away from a field or an action, use [resource access](resource-access.md).

### Changing the shortcut

To open the assistant with other keys, use the `KeyBindings` method. Your keys replace `Cmd+J`:

```go title="admin/assistant.go"
import "halogenhq.dev/halogen/assistant"

// AssistantOnModI opens with Cmd+I or Ctrl+I.
func AssistantOnModI() *assistant.Assistant {
	return assistant.New().KeyBindings("mod+i")
}

```

`mod` stands for `Cmd` on a Mac and `Ctrl` elsewhere.

### Letting it run an action of a page or the panel

You open the actions of a resource on the [resource](resource-access.md). For an action of a page or of the whole panel, use the assistant's `Action` method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource).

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

- It names up to ten records and counts the rest. If your records have similar names, give a table column a `CardDescription`, which appears below the name.
- If a secret field changes, it shows only the value the field would get.
- If it links records, it names the record they belong to and shows the values that the link would hold.
- It shows the [extra inputs](../forms/fields.md#extra-inputs) of a form too.

To show the changes of related records, Halogen saves them in a transaction and rolls it back. The hooks of the repeater, such as `AfterCreate`, run at that moment, and again when the user approves. If a hook sends an email or calls another service, do that in `db.AfterCommit`.

When the user approves, Halogen checks their permission again. It also checks that the records haven't changed since the assistant read them, unless the resource [doesn't check versions](../resources/editing-records.md). For an action, it does this only if you [require the version](../actions/results-and-undo.md#requiring-the-version-the-user-saw).

The change then runs once, on the same records the proposal listed. A record that matches the search only later isn't included.

A proposal lapses after one hour. If the user sends another message first, the open proposals are declined.

Some changes can be taken back. The proposal says so before the user decides, and offers **Undo** afterwards. This works for an action you marked as `Undoable`, and for a [soft delete](../resources/deleting-records.md) if the user may restore the record.

**Undo** stays under the step for ten minutes. Once the user takes it, the step says so, such as "Ran Approve, undone". Records that changed after the run keep their values, and the step counts the ones that were put back, such as "Ran Approve, 3 of 5 undone". The text of the earlier answer stays as it was, but the model learns of the undo with the user's next message.

### Checking what the model received

Each answer lists the steps the assistant took. The user may open a step to see what was sent to the AI provider.

A message may hold up to 10,000 characters. With each message, the model receives up to 40 of the latest messages of the conversation, starting from one that the user wrote. Older messages stay in the panel, but the model doesn't see them.

## Limiting use and cost

You may limit how much each user asks and how long an answer may take:

```go title="admin/assistant.go"
import (
	"time"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/assistant"
)

// LimitedAssistant holds each member of the team to five messages a minute
// and 200,000 tokens a day, and keeps a conversation for 30 days.
func LimitedAssistant() *assistant.Assistant {
	return assistant.New().
		RateLimit(rate.PerMinute(5)).
		DailyTokenBudget(200_000).
		MaxSteps(6).
		Retention(30 * 24 * time.Hour)
}

```

Each method replaces a default:

- `RateLimit` sets how many messages a user may send. The default is 10 per minute in each panel.
- `DailyTokenBudget` sets how many tokens a user may spend in a day. The default is 1,000,000.
- `MaxSteps` sets how many times one answer may call the model, from 1 to 50. The default is 10.
- `Retention` sets how long a conversation is kept after its last message. The default is 90 days, and the `halogen:prune` command deletes the old ones.

A user who reaches a limit is told so and may ask again later. The request gets the status `429`, with the seconds to wait in `Retry-After`.

Questions in a [discussion](../panels/collaboration.md#assistant) count toward these limits too.

The daily budget counts the tokens that your provider reports, in every panel and tenant together. It starts again at midnight in the panel's time zone, and deleting a conversation doesn't give tokens back. A budget of zero isn't allowed. To let users spend as much as they like, use `WithoutDailyTokenBudget`.

Halogen checks the budget before each step, and lets a step that has started finish. A user with several answers running may therefore go over the budget by one step for each.

Two limits can't be changed. An answer may use at most 20 tools, 8 of them in one step, and it stops after five minutes. The five minutes start again when the user approves a change. Changes that already ran before the answer stopped are kept.

## Setting the provider in code

### Using a gateway

If your company sends its AI traffic through a gateway, pass a provider to the `Provider` method. It replaces the one in your `.env` file:

```go title="admin/assistant.go"
import "halogenhq.dev/halogen/assistant"

// Assistant sends its messages through the company's gateway.
func Assistant(key string) *assistant.Assistant {
	return assistant.New().Provider(
		assistant.NewAnthropic(key).
			BaseURL("https://ai-gateway.example.com/v1").
			DefaultModel("claude-sonnet-5-5"),
	)
}

```

The provider has these parts:

- `assistant.NewAnthropic` takes your key. For OpenAI, use `assistant.NewOpenAI`, which has the same methods.
- `BaseURL` sets the address. By default, it is the address of Anthropic or OpenAI.
- `DefaultModel` sets the model. By default, it is the one in the [table above](#providers).

### Using another service

Many services accept the same requests as OpenAI's Chat Completions. To use one, pass its address to `assistant.NewOpenAICompatible`. If the service needs a key, set it with the `APIKey` method. Name a model with `DefaultModel`, because there is no default here:

```go title="admin/assistant.go"
import "halogenhq.dev/halogen/assistant"

// Assistant answers on Groq's endpoint, under the key that the app keeps for it.
func Assistant(groqKey string) *assistant.Assistant {
	return assistant.New().Provider(
		assistant.NewOpenAICompatible("https://api.groq.com/openai/v1").
			APIKey(groqKey).
			DefaultModel("openai/gpt-oss-120b"),
	)
}

```

### Choosing a provider for each user

If different users need different models, pass a function to the `ProviderFunc` method. It runs for every message. Here, admins use the provider in your `.env` file, and the rest of the team uses a server in the building:

```go title="admin/assistant.go"
import (
	"context"
	"errors"

	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// Assistant gives the admins the provider in the environment, and the rest of the
// team the store's own server, so their questions stay in the building.
func Assistant() *assistant.Assistant {
	return assistant.New().ProviderFunc(func(ctx context.Context, user *models.User) (assistant.TextProvider, error) {
		if user.Role == models.RoleAdmin {
			if provider := assistant.EnvironmentProvider(ctx); provider != nil {
				return provider, nil
			}
			return nil, errors.New("set AI_PROVIDER")
		}

		return assistant.NewOpenAICompatible("http://ollama.internal:11434/v1").DefaultModel("llama3.3"), nil
	})
}

```

`assistant.EnvironmentProvider` returns the provider in the environment, or `nil` if there is none or a setting is missing.

### Writing your own provider

If none of these fits, you may write a provider yourself. Its one method receives the conversation and returns the answer piece by piece. This provider answers every message with a notice:

```go title="admin/assistant.go"
import (
	"context"
	"iter"

	"halogenhq.dev/halogen/assistant"
)

// Paused answers every message with a notice while the store renews its contract with its AI provider.
type Paused struct{}

// StreamStep gives the notice as the step's text, and ends the step.
func (Paused) StreamStep(_ context.Context, _ assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	const notice = "The assistant is paused until Monday."
	return func(yield func(assistant.StepEvent, error) bool) {
		if !yield(assistant.TextDelta{Delta: notice}, nil) {
			return
		}
		yield(assistant.StepResponse{Text: notice, FinishReason: assistant.FinishReasonStop}, nil)
	}
}

// Assistant answers with the notice.
func Assistant() *assistant.Assistant {
	return assistant.New().Provider(Paused{})
}

```

Implement `TextProvider`. Send a `TextDelta` for each piece of text, a `ToolCall` for each complete call and a `Usage` when you know the tokens, then `StepResponse` at the end.

To fall back to a second provider, call it when the first one fails to start with an error that `assistant.IsFailoverable` accepts.

## Available methods

The first two are methods of the panel. The provider settings belong to a provider, and the others to the assistant.

| Option | Method | Does |
|---|---|---|
| Assistant | `Panel.Assistant`, `assistant.New` | Adds the assistant to the panel. |
| Conversations | `Panel.Conversations`, `assistant.NewConversations` | Sets where conversations are kept. Required. |
| Who may use it | `VisibleFor` | Limits the assistant to some users. |
| First screen | `Description`, `Suggestions`, `SuggestionsFunc` | Sets the text and up to four questions of an empty conversation. |
| Instructions | `Instructions` | Explains your business to the model. |
| Shortcut | `KeyBindings` | Replaces `Cmd+J` and `Ctrl+J`. |
| Actions | `Action` | Opens an action of a page or the panel. |
| Messages | `RateLimit` | Limits the messages of each user, 10 per minute by default. |
| Tokens | `DailyTokenBudget`, `WithoutDailyTokenBudget` | Changes or removes the daily budget of 1,000,000 tokens. |
| Steps | `MaxSteps` | Limits the model calls of one answer, 10 by default. |
| History | `Retention` | Sets how long conversations are kept, 90 days by default. |
| Provider | `Provider`, `ProviderFunc` | Sets the provider for everyone or for each user. |
| Providers | `NewAnthropic`, `NewOpenAI`, `NewOpenAICompatible` | Create a provider in code. |
| Provider settings | `BaseURL`, `DefaultModel`, and `APIKey` for a compatible service | Set the address, the model and the key of a provider. |
| Screens | `ShareScreensFor`, `Widgets` | See [Assistant Screens](assistant-screens.md). |
