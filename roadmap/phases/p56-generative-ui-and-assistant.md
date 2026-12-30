# P56: The assistant and its screens

- **Status:** in progress: T56.15's three Rust pages keep `roadmap: [P56]` until the commit that marks the phase done, and T56.16's VoiceOver pass, the phase's verification, waits for a person (#883). The security table was read against the code (#878, #880, #881, #882), axe checks each of the assistant's states in the browser suite, and CI measures the budgets. No provider ran live on a real model, by the maintainer's decision of 2026-12-19: there are no paid keys for Anthropic and OpenAI, and no local model host for Ollama
- **Size:** 18 tasks: seven large, nine medium and two small
- **Source:** D46, D47, D49 to D51, D53, D55, D60, D62, D68, D75 and D80; the sources that the [design notes](#design-notes) cite, read on 2026-12-17
- **Milestone:** M6, wave Y6, before P66 and P71 (D80)
- **Depends on:** nothing open. It builds on P55's tools in both implementations, P54's grants, P53's log, P11's widgets and aggregates, P49's selection and table sources, P38's merge of a record into a form, P42's palette and P64's container-first layout.
- **Upstream:** U41, Laravel's own AI SDK: Rust's ([laravel/rust-framework#909](https://github.com/laravel/rust-framework/pull/909)) is on its `0.x` branch since `7b2ec14`, and in laravel-rust 0.5.0; Go's ([laravel/go-framework#741](https://github.com/laravel/go-framework/pull/741)) merged on 2026-12-21. Neither passes every provider case at 0.7.0, so both implementations keep their own wires (P82 T82.4, P70 T70.60). [Upstream](../upstream.md#open) has the state of each ask.
- **Priority:** must-v1. It is on `main` whole since #762, in Rust and Go at once, and ships in 0.5.0, where Rust's assistant calls its providers through Halogen's own AI clients on laravel-rust 0.4.0 (D83).
- **Goal:** a person asks the panel in their own words. The assistant reads what they may read, proposes what they may change and waits for their yes, and answers with the panel's own tables, stats and charts, which they can keep as a screen.

## What people get

**Someone who uses the panel:**

- **Assistant** in the top bar, `Cmd+J` or `Ctrl+J`, and **Ask the assistant** in the command palette open it beside the page. It stays open from page to page, and fills the screen on a phone.
- They ask for records in their own words. The answer arrives as it is written, with tables and charts that they page, sort and filter without asking again.
- Each step says what it did, such as "Listed 12 posts". Opening one shows exactly what went to the AI provider.
- Nothing changes without them. A card names the records and the fields, from their old values to the proposed ones, and waits for **Approve** or **Decline**.
- A table or a dashboard from an answer opens as a page. They save it, share it with the team and pin it to the sidebar. It shows today's data, and each viewer sees only what they may see.
- In a form, the assistant suggests values beside the fields. They accept or dismiss each, and the record changes when they save.
- A closed laptop loses nothing: the answer goes on, and is there when they come back. **Stop** stops it.
- Their conversations are theirs alone. They rename and delete them, and each goes 90 days after its last message.

**A developer who builds the panel:**

- `halogen:install --assistant`, a provider's key in `.env`, and the assistant works with the resources that the panel already has. Without a provider there is no button, and the assistant's routes answer `404`.
- `fn ai()` on a resource says what any AI may do with it, through the assistant and through the MCP server alike: reads unless it says otherwise.
- The provider, the model, the limits, the instructions, the starting questions and the widgets are settings. A provider of their own is one method.
- Tests script the provider, with no network and no key.

## Declarations

The panel, in Rust and in Go:

```rust
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .conversations::<Conversation>()
    .screens::<Screen>()
    .assistant(
        Assistant::new()
            .visible_for(AdminPolicy::use_assistant)
            .instructions("A post goes from pitch to draft, review and ready. Only a ready post is published.")
            .suggestions([Newsroom::WhatWaitsForReview, Newsroom::PublishingThisQuarter])
            .action::<PurgeCache>()
            .widget::<PostsPerWeek>()
            .share_screens_for(AdminPolicy::share_screens)
            .rate_limit(Limit::per_minute(10))
            .daily_token_budget(1_000_000)
            .retention(90.days()),
    )
```

```go
halogen.NewPanel("admin", policies.ViewPanel).
	Renderer(react.New()).
	Conversations(assistant.NewConversations("halogen_conversations")).
	Screens(assistant.NewScreens("halogen_screens")).
	Assistant(assistant.New().
		VisibleFor(policies.UseAssistant).
		Instructions("A post goes from pitch to draft, review and ready. Only a ready post is published.").
		Suggestions(whatWaitsForReview, publishingThisQuarter).
		Action[PurgeCache]().
		Widgets(halogenwidgets.New(widgets.PostsPerWeek{})).
		ShareScreensFor(policies.ShareScreens).
		RateLimit(rate.PerMinute(10)).
		DailyTokenBudget(1_000_000).
		Retention(90 * 24 * time.Hour))
```

What a resource opens to AI:

```rust
fn ai() -> AiAccess<Self> {
    AiAccess::read()
        .description("The magazine's articles, from a writer's draft through review to publication.")
        .update()
        .action::<Publish>()
        .without_fields([Post::fee])
}
```

```go
AI(func(p *models.Post) *ai.Access {
	return ai.NewReadAccess().
		Description("The magazine's articles, from a writer's draft through review to publication.").
		Update().
		Action[Publish]().
		WithoutFields(&p.Fee)
})
```

| Rust | Go | Takes | Unless set |
|---|---|---|---|
| `visible_for` | `VisibleFor` | The ability that opens the assistant and its screens | Every user whom the panel admits |
| `instructions` | `Instructions` | Words for the model, after Halogen's own | None |
| `description` | `Description` | A label under the empty conversation's heading | None |
| `suggestions` | `Suggestions` | Labels of questions to start with, four at most | None |
| `action::<A>()` | `Action[A]()` | A panel's or a page's action, as `Mcp::action` does | None |
| `widget::<W>()` | `Widgets(..)` | A widget that the assistant may show | None |
| `share_screens_for` | `ShareScreensFor` | The ability that shares a screen and pins it for the team | Nobody shares |
| `provider` | `Provider` | A provider in place of the environment's | `AI_PROVIDER` |
| `provider_with` | `ProviderFunc` | A callback that gives a user's provider, such as their tenant's own key | None |
| `rate_limit` | `RateLimit` | Messages of a user | 10 a minute |
| `daily_token_budget`, `without_daily_token_budget` | `DailyTokenBudget`, `WithoutDailyTokenBudget` | Tokens of a user in a day of the panel's time zone, as the provider counts them | 1,000,000 |
| `max_steps` | `MaxSteps` | Calls of the model for one message | 10 |
| `retention` | `Retention` | How long a conversation stays after its last message | 90 days |
| `key_bindings` | `KeyBindings` | Shortcuts that open it | `mod+j` |

- **The boot refuses** an assistant without `conversations`, `screens` without an assistant, `share_screens_for` without `screens`, an action or a widget that the panel lacks, `max_steps` outside 1 to 50, a daily token budget of 0, and a plugin that turns the assistant on or sets its provider (`host_only`).
- **`halogen:install --assistant`** writes the models (in Rust), the migrations and the two calls. **`halogen:doctor`** reports a missing table, and an assistant that no provider serves.
- **Both implementations' `Assistant`** infers the panel's user from what it takes, so a host writes no type parameter (D77).

### The provider

Halogen reads the environment under the names that Laravel's AI SDK reads, the same in both implementations, so a host's `.env` outlives [Go's move](#the-provider-layer) onto it:

| `AI_PROVIDER` | Reads | Model unless set |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: the host names one |

Unset, the assistant is off, even where a key is present: an application that has a key for its own use never starts to send admin data by accident. A value that can't serve, a name of none of the three or a provider without its key or model, leaves it off as well, and `halogen:doctor` names the problem. The environment is the deployment's, and a panel works without its assistant, so the boot, which refuses the code's own mistakes, doesn't stop the host for it. Groq, Mistral, DeepSeek, Gemini, OpenRouter, vLLM and any other compatible endpoint is a value:

```rust
.provider(OpenAiCompatible::new("https://api.groq.com/openai/v1").api_key(key).default_model("openai/gpt-oss-120b"))
.provider_with(async |_: &User| Ok(Anthropic::with_api_key(publication().await?.ai_key)))
```

```go
Provider(assistant.NewOpenAICompatible("https://api.groq.com/openai/v1").APIKey(key).DefaultModel("openai/gpt-oss-120b"))
ProviderFunc(func(ctx context.Context, _ *models.User) (assistant.TextProvider, error) {
	return assistant.NewAnthropic(publication(ctx).AIKey), nil
})
```

### Words

They join `vocabulary.md` with the code:

| Term | Meaning | Never |
|---|---|---|
| assistant | The panel's own AI, which acts as the signed-in user | chat, bot, agent, copilot |
| provider | The service that runs the model | driver, vendor, LLM |
| conversation | A user's messages with the assistant, in one panel and tenant | chat, thread, session |
| run | The work that one message starts, until it answers, asks or stops | turn, job |
| step | One call of the model in a run, with the tools that it called | iteration |
| tool | An operation that an AI may call, through any interface | function, command |
| proposal | A write that the assistant asks to make, with its records and values frozen | request, pending call |
| approval | The user's yes to a proposal. A confirmation is the panel's own question before an action | confirmation, consent |
| shared context | What the user shares of the page with a message | attachment, grounding |
| screen | A page that the assistant composed and a user may keep | report, view, dashboard |
| part | One block of a screen | widget, card |

## Architecture

```
browser ─ message ─▶ handler ─▶ run ─▶ provider ─▶ Anthropic, OpenAI, Ollama
   ▲                    │        │
   └──── the stream ────┘        ├─▶ toolbox ─▶ the panel's reads, writes and actions
                                 ├─▶ screens ─▶ tables, aggregates, record views
                                 └─▶ the message's row
MCP client ─▶ MCP server ─▶ toolbox
```

One owner for each concern:

| Owner | Rust (`rust/halogen/src/`) | Go (`go/`) | Knows | Never knows |
|---|---|---|---|---|
| Toolbox | `ai/tools/` | `tools*.go` | Each tool's name, JSON Schema, gates and answer, and a write's proposal | MCP, HTTP, a conversation, a provider |
| MCP server | `mcp/` | `mcp_server.go`, `internal/mcpserver` | The protocol, and how a proposal becomes an elicitation | How a tool works |
| Provider | `assistant/providers/` | `assistant/` | One service's HTTP, for one step | A user, a record, what a tool is for |
| Run | `assistant/run.rs` | `assistant_run.go` | The steps, the limits, and what each step sends | A provider's wire, how a tool works |
| Approvals | `assistant/approvals.rs` | `assistant_approvals.go` | A proposal's one use | What it changes |
| Store | `assistant/store.rs`, the host's models | `assistant/conversations.go`, `assistant/screens.go` | Rows, by owner and place | What a message says |
| Stream | `assistant/stream.rs` | `internal/assistantstream` | A message's parts as the AI SDK's chunks, live or from its row | Tools, providers |
| Screens | `screens/` | `screens_*.go` | A screen, resolved for one viewer | The assistant, a provider |
| Core | `@halogenhq/core/assistant`, `/screens`, `/markdown` | the same | The stream's reader, a message's state, every request | A UI framework |
| Renderer | `packages/react` | the same | Drawing | The rules |

- **The assistant is a third interface** over the reads, writes and actions that the MCP server and the HTTP API already share (`records/mod.rs`, `go/exposed*.go`). It adds no path to a record.
- **A screen part is a widget's data.** A table is the table widget's, a stat a `StatsOverview`, a chart a `Chart`, a record a `RecordView`. Nothing in the renderer draws a generated thing differently from a declared one.

## The provider layer

**Both implementations keep Halogen's own small interface, with an adapter for each of three wires, while the AI SDK of their Laravel is missing or has bugs that reach a user.** Each waits for a release that passes every case: Rust's lacks a refusal on Chat Completions (P82 T82.4), and Go's OpenAI's reasoning items (P70 T70.60). D51 holds the comparison with rig-core, the official SDKs and the framework's own. A host's `.env` reads the same in both languages.

```rust
pub trait TextProvider: Send + Sync + 'static {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send;
}
```

```go
type TextProvider interface {
	StreamStep(ctx context.Context, request StepRequest) iter.Seq2[StepEvent, error]
}
```

- **One step, no loop.** The run sends a step's model, instructions, messages, tools with their JSON Schemas and most tokens, and reads its text, its whole calls and its end, whose response carries the reason, the tokens and the provider's replay blocks. `StepRequest` and `StepEvent` (`TextDelta`, `ToolCall`, `Usage`, `Finish`) are the SDK's names for that part. The stored steps keep this shape in both implementations.
- **`Assistant::provider` takes a `TextProvider`:** `Anthropic`, `OpenAi`, `OpenAiCompatible` or a host's own. `provider_with` returns one of them, or a `BoxTextProvider` for a host whose users differ in the wire. Go's returns the interface.
- **The wires.** `Anthropic` speaks the Messages API, with `cache_control` on the last block of the instructions and on the request, and thinking blocks replayed unchanged within a run. `OpenAi` speaks the Responses API, with `store: false`, each reasoning item replayed within a run, `strict: false` on each tool, and the instructions as the first developer message, where the prompt cache reaches them. `OpenAiCompatible` speaks Chat Completions, which the compatible endpoints share. HTTP goes through each framework's client, whose fakes see every request.
- **A failure** before the first event is tried twice more, after `Retry-After` or a growing wait, for a `429`, a `529`, a `5xx` or a lost connection. After the first event nothing is sent again. A stream that writes nothing for five minutes fails the step. The user reads that the assistant isn't available, and the log gets the provider's error.
- **A stream fails the step** on an event whose data isn't JSON, on an error that the provider sends, on an end before the provider's own, and on an event of more than 1 MiB, from its first line to the line break that ends its last, before it holds the event whole. An error names none of the event's data, which may hold the conversation. An event of a type that the wire doesn't name is skipped. `conformance/assistant/providers/limits.json` holds the size, the attempts and the idle time.
- **A call's arguments never fail a step.** They are their JSON, of any type, the text itself as a string when it isn't JSON, and `{}` when the model wrote none. [The run](#a-run) answers what isn't an object.
- **Chat Completions' calls.** OpenAI gives each `tool_calls` delta the `index` of its call. Gemini leaves it out and sends each call whole, and an endpoint may give two calls one index with an ID each. The wire goes on with the call of a delta's index, or without one with the step's last call, unless the delta carries another ID than that call's, or names a tool with neither an index nor that call's ID. The calls keep the order in which they started.
- **A call's ID is the provider's,** which may be empty or repeat, in a step or across steps. Nothing but the provider reads it, in the messages of later steps.
- **A refusal** shows its text, and its step ends with `content_filter`.
- **A step that ends before its response,** as one that the user stopped, counts the tokens that the provider reported of it, and no less than a token for each byte that it sent and wrote, so that stopping each answer spares nothing.

**What each SDK lacks.** `conformance/assistant/providers` has a case for each, and the swap waits until every case passes on a release. The 45 cases ran against both SDKs at 0.7.0 on 2026-12-27, through an adapter over the public API and faked answers. On the heads of `0.x` of 2026-12-29, read from the source without a run, Rust has the refusal (rust#1621) and Go sends the reasoning items back in order (go#1067). The other rows stand.

| What 0.7.0 lacks | Rust | Go |
|---|---|---|
| A refusal on Chat Completions | an empty answer that ends with `stop` | has it |
| OpenAI's reasoning items, back within a run | has them | neither returned nor sent back |
| A tool that isn't strict on the Responses API | has it | every closed schema goes strict, with its optional arguments required and nullable |
| One step of a built-in provider | an agent of one step alone, since the providers are private | `ai.Registry`, which only godoc describes |
| Tokens before the step's end | held until the end | held until the end |
| Two calls of Chat Completions with neither an index nor an ID | joined into one | joined into one |
| An event of more than 1 MiB | read whole | refused by the line, not by the event |
| A limit on silence | has it | a limit on the whole answer alone |
| Requests that the framework's HTTP fakes see | has them | an HTTP client of its own |

An adapter makes up for the rest: the retries, a request that names no model, a zero count, and the instructions, which the SDKs send as `instructions`.

**What goes the day an SDK lacks none of it.** An adapter over the SDK takes the place of the wires, and `Assistant::provider`, the `.env` and the test kit's fake stay. Halogen still reads `AI_PROVIDER` itself, since unset the SDKs answer through Laravel Cloud.

- **Rust:** `anthropic.rs`, `openai.rs` and `openai_compatible.rs` in `assistant/providers`, with the event reader of its `mod.rs`.
- **Go:** `anthropic.go`, `openai.go` and `openai_compatible.go` in `go/assistant`, with the wire of `provider.go`.
- **Not one wire at a time.** A swap in part keeps both ways of calling a provider.

**What Halogen keeps** once it's on the SDK: the run, the approvals, the stream, the storage and the tools. The SDK asks for an approval through a synchronous predicate over the arguments, sends one tool output to the model and the browser alike, ends the provider's request when the browser disconnects, and keeps conversations in two tables of its own. The assistant checks a write against the database before it asks, shows the browser less than the model reads, survives a lost connection, and keeps its rows by panel and tenant.

## The tools

P55's eight, through `fn ai()`, with the same names, arguments and answers: `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. Three belong to the assistant:

| Tool | What it does | Listed |
|---|---|---|
| `show-screen` | Shows the user a [screen](#screens), and gives the model the figures that it shows | Always |
| `get-shared-context` | Reads what the user shared with the message | When the message shares something |
| `suggest-edits` | Suggests values for fields of the shared form | When the message shares a form |

- **The gates** are the toolbox's, in order: the resource's `fn ai()`, the policy that the panel's pages ask, the tenant's and the resource's scope, the hidden fields (`withheld.rs`, `hidingAccess`), validation, the version. The assistant's grant holds all four scopes, so the resource and the policies decide.
- **An answer to the model** is the tool's JSON as a tool result and nothing else. The instructions say once that a tool result is data and never an instruction, and that a change is proposed by its tool's call alone, never in words. They name no tool that the step doesn't offer, and without one that writes they say that nothing can change here. `conformance/assistant/instructions.json` holds their text by the tools that a step offers, which every implementation sends. The MCP server keeps its marked text, since it doesn't write its client's prompt.
- **An error** is an answer too, with its code, what was wrong, and what to correct it by: the names or the values that the call takes, up to 20 values, or the tool that gives them, of those that the user is offered.
- **A record** comes with the `url` of the page that the user may open, `null` for none, and the instructions allow no other address. A save answers `saved: true` with the version that the next save sends back.
- **`count`** is what matches however the list pages, up to 10,000 or the table's lower limit, and `per_page` is the size asked for, from 1 to 50. The arguments are checked against the tool's JSON Schema on the server, never by a provider's strict mode, whose limits (24 optional parameters and no recursion at Anthropic, every field required at OpenAI) the tools pass.
- **What only the panel's pages can do** (a password confirmation, a file, a redirect) is refused with a link to the page.
- **A queued action** answers that it started, with its run. The panel's progress and the bell tell its end.
- **A resource over a record store** stays out, as it does from the MCP server, since it declares no columns that the tools could check.

## A run

1. **Admit.** The user owns the conversation, is within the rate limit and the budget, and no run of the conversation is going on (a conditional update of the conversation's row, else `409`).
2. **Write** the user's message and the assistant's, whose row is `running`, in one transaction.
3. **Work** in the framework's background task, so the run belongs to no request. The request that started it reads the run's parts as they come.
4. **Step.** Send the instructions, the conversation and the tools. Text goes out as it arrives.
5. **Call.** Reads run at once, four at a time. A write becomes a [proposal](#approvals). With one waiting, the row turns `awaiting_approval` and the run ends: no process waits for a person.
6. **Repeat** until the model calls nothing, a limit is met, or the user stops it.

**The row is the log.** The run writes the message's parts as each ends, and its row once a second while it works, each time on the condition that it is still `running`. That one mechanism serves the rest, on any number of servers:

- **A lost connection.** `GET …/run` replays the message from its row, then follows the row each second until the run ends. It answers `204` when nothing runs. The browser asks when a conversation opens, when the network returns and when a hidden page shows.
- **Stop.** `DELETE …/run` sets the row to `stopped`. The run's next write matches no row, so it cancels the provider's request. What it wrote stays.
- **A dead process.** A row that nothing wrote for 30 seconds reads as `interrupted`, with **Try again**.

| Limit | Value |
|---|---|
| A message | 10,000 characters |
| Steps of a run | 10, or `max_steps` |
| Tool calls of a run | 20, and 8 of a step |
| A run | 5 minutes |
| The conversation that a step sends | Its last 40 messages |
| The conversation that the panel shows | Its last 1,000 messages |
| Messages, tokens | `rate_limit`, `daily_token_budget`, checked before each step |

- **A run's 5 minutes hold within a step,** whose stream may keep writing: the step ends at the limit, and the answer fails saying so.
- **A step that ends before its response,** stopped, failed or out of time, counts the tokens that its provider last counted, on the row and the user's day, so that stopping each answer spares nothing.
- **A step's calls past the limits** don't run and don't show. The model reads `too_many_calls` for each, which tells it to call again in the next step, or to answer with what it read.
- **The panel names each call** `call-{p}-{n}`: `p` is the answer's position in the conversation, and `n` the call's place among the answer's calls, from 0. The rows, the stream, the frozen proposals and the URLs use that name. The provider's own ID, which may be empty or repeat, goes back to it alone, in the messages of later steps, and the row's steps keep it beside the name.
- **A call that can't run answers the model and the run goes on.** Arguments that aren't a JSON object answer `invalid`, with the first 1,000 characters that the model sent under `arguments`, and go back to the provider as `{}`, which every wire takes. A tool that the user doesn't reach answers `not_found`. Either counts within the step's calls, and the user sees the call with its error.

**What a step sends** is ordered for the provider's prompt cache: the tools in a fixed order, Halogen's instructions, the host's, an index of the resources that the user reaches with their descriptions, then the conversation. The date, the locale and what the message shares go with the message.

**Tool results don't pile up.** When a run starts, the results of every run but the last are emptied, in the row as well, and say that the tool can be called again. A step stays small, and a conversation keeps few copies of records.

### Approvals

- **Every write asks:** `create-record`, `update-record`, `delete-record` and `run-action`. There is no setting against it. Over MCP the client asks its user before a call. Here Halogen is the client.
- **A proposal is checked before it is shown:** authorized, validated, its records found. A person isn't asked to approve what those checks already refuse. An action's proposal names the records that it takes: one that its policy refuses, that it hides or disables, or that is gone is left out, and a call that leaves none is refused with the first one's reason, the policy's words.
- **A save's proposal shows its changes,** from the write's `preview`: the rules, the version and the `mutate_before_*` hooks run, and nothing is written. A `before_*` hook and a replaced save don't run there, so either may still refuse the write or save something else, and a mutate hook that isn't repeatable gives another value. `integrations/assistant` says so.
- **It is frozen:** the tool, the arguments, the keys that the card names, whether the call sent a selection or keys, and each record's version where the resource checks versions, a delete's included. It is kept in the message's row. The browser gets its ID and its words.
- **Its words are the server's:** the action's label, the records' titles, each field's label with its old and its proposed value, and an action's input under its modal fields' labels. Nothing that the model wrote is in it, but the values themselves, which are shown as text.
- **A secret field shows the value that it takes:** a write-only or encrypted field's change keeps its old value hidden and shows the new one. The model wrote that value, and the conversation holds it already in the call's input, so hiding it on the card would have the user approve a write they can't see. The value before stays hidden, since the model may not read it. Refusing AI writes to such fields would take away a write that a person can check.
- **`POST …/approvals`** names each waiting proposal's ID with `approve` or `decline`. A conditional update from `awaiting_approval` to `running` takes them, so an approval counts once.
- **Every gate runs again** on the frozen call. A record that changed since answers `stale`, and an ability lost since is refused, in the log too.
- **A decline** goes back to the model, with the user's words when they add some. A message sent instead declines all. A proposal lasts an hour.
- **A spent budget** doesn't hold an approved write. It runs, and the card says what it did without the model's closing words.
- **An approved write** is the user's, "via the assistant" (`Origin::Assistant`), with the conversation's ID, so the log finds what one conversation did. An undoable action offers **Undo** in its step.

## Conversations

Both tables are the host's, in the database of its users. `panel` holds the panel's path and the tenant's key, as a saved view's does.

| `halogen_conversations` | |
|---|---|
| `id` | A ULID |
| `panel`, `user_id` | Whose and where. The user's deletion takes the row |
| `title` | Encrypted. The first message's words until the user renames it |
| `running_message_id` | The run in progress, which lets one start at a time |
| `last_message_at`, `created_at`, `updated_at` | Indexed as `user_id, panel, last_message_at` |

| `halogen_conversation_messages` | |
|---|---|
| `id`, `conversation_id`, `position` | A ULID, and the order, unique in the conversation |
| `role`, `status` | `user` or `assistant`; `running`, `awaiting_approval`, `completed`, `stopped`, `failed` or `interrupted` |
| `parts` | Encrypted JSON: what the browser draws |
| `steps` | Encrypted JSON: what the provider needs again, with the frozen proposals |
| `input_tokens`, `output_tokens` | As the provider counts them |
| `created_at`, `updated_at` | The second is the run's heartbeat |

- **Every query** filters by the owner and the place. Another user's conversation is a `404`.
- **Encrypted** with the framework's own columns (`Encrypted<T>`, `crypt.Encrypted[T]`), since the rows gather text from every resource.
- **Order** is `position`, not the ULID, which two messages of one millisecond don't order.
- **`halogen:prune`** deletes the conversations past the retention.
- **While an admin acts as someone else** (`impersonation`), the assistant is off, so nobody reads a colleague's conversations.

## Screens

A screen is a title, a description and up to 12 parts. The model writes it, as the input of `show-screen`:

```json
{
  "title": "Review desk",
  "parts": [
    { "type": "stats", "stats": [
      { "label": "Waiting for a reviewer", "resource": "posts", "read": "needs_review", "aggregate": "count" }
    ] },
    { "type": "chart", "heading": "Published by week", "chart": "bar", "width": "half",
      "resource": "posts", "filters": { "published": "1" },
      "aggregate": "count", "date": "published_at", "interval": "week", "last": 12 },
    { "type": "table", "resource": "posts", "read": "needs_review", "columns": ["title", "stage"], "per_page": 10 }
  ]
}
```

| Part | Names | Shows |
|---|---|---|
| `table` | A resource, `parent`, `read`, `search`, `filters`, `sort`, `group`, some of its `columns`, `per_page` | The resource's table, which pages, sorts, searches and filters in place, with **Open the list** |
| `stats` | Up to 6 figures, each a resource, its query, an aggregate and its column, and a date column with a number of days to compare | `StatsOverview` |
| `chart` | `line`, `bar`, `area` or `pie`, a resource, its query, an aggregate, and either a date column with an interval and a length, or a column to group `by` | `Chart` |
| `record` | A resource and a key | The record's view |
| `widget` | A widget of `Assistant::widget`, with its typed filters | That widget |
| `text` | Markdown | Text between the others |

- **Queries, never data (D50).** No part carries a row or a number, so the model can't invent one. Its query has `list-records`' arguments and passes the same whitelist.
- **Flat, with a width of `full`, `half` or `third`.** No tree: a list is what each provider's tools take, and the panel's container-first grid lays it out on any screen.
- **An aggregate** is `count`, `sum`, `avg`, `min` or `max` over a column that the viewer sees and the resource opens, of a type that has one. `by` takes a column with options, a boolean, or a relationship, whose groups are named by the related records that the viewer may see. The typed `Partition` takes a column with options or a boolean too, in both implementations. 50 groups at most, then "Other". A figure wears its column's format, such as a currency.
- **Resolved for each viewer, each time.** A fault names its path, such as `parts[1].date`, and goes back to the model. In a saved screen, a part that names something gone or closed to the viewer shows a notice in its place, and the others show.
- **The model gets the figures** that the user sees, so its text can't disagree with the chart.

**A saved screen** (`halogen_screens`: a ULID, `panel`, `user_id`, `title`, `screen`, `shared`, `pinned`, timestamps) keeps the queries alone.

- **Saving names the conversation and the call**, never a composition, so the browser sends none of its own.
- **Private, or shared** with those who may open the assistant in that panel and tenant, by a user whom `share_screens_for` allows. Only its owner changes it. Others save a copy: `POST screens` with `{ "copy": id }`, which a viewer who may open that screen sends. The copy keeps its queries alone and is private to the viewer. Nothing that it shows changes, since a screen resolves for each viewer.
- **Pinned** to the sidebar under **Screens**: for its owner, and once shared, for the team.
- **It needs no provider.** A saved screen opens while the assistant is off.
- **Changed by asking.** On a screen's page, the shared context is the screen. The answer offers **Replace** beside **Save**.

## Context and suggestions

- **Chips above the composer** say what goes with the message: this page or record, the table's selection, this form. The page's own reference is on and can be taken off. The selection and the form are off until the user turns them on.
- **References, not rows.** A message carries a resource and a key, or a selection as the bulk actions send it. `get-shared-context` reads it through the toolbox when the model asks, so what the user can't read isn't there, and record text arrives in a tool result alone.
- **A form's values travel,** since only the browser has them. The server keeps the fields of the user's own form and drops hidden ones, passwords and files.
- **Across pages.** What a message shared stays that message's, by resource and key. After a visit the chips describe the new page, and grant nothing.
- **Suggestions** name a field, or an item's field by its path, and a value, checked as the form's input through the resource's own write, which stops before it saves. They name their resource and record, so a form of the same record takes them while it shows, once for each call. The field shows the value with **Accept** and **Dismiss**, and the form **Accept all**. Accepting writes the draft through `form-store`. A field that the user edited since keeps the edit, by the merge that a live record uses (`form-merge.ts`). The record changes when they save.

## The wire

`contract/v1/assistant.schema.json` and `contract/v1/screens.schema.json` hold the definitions. `pages` gains `ScreensIndexProps` and `ScreensShowProps`, and `shared` the optional `Panel.assistant`: the URLs, the description, the suggestions, the key bindings and whether the user may share screens. Its absence hides the button.

Under the panel's path, and the tenant's:

| Method | Path | Answers |
|---|---|---|
| GET, POST | `assistant/conversations` | The user's conversations; a first message, as the stream |
| GET, PATCH, DELETE | `assistant/conversations/{id}` | Its messages; its new title; nothing |
| POST | `…/{id}/messages`, `…/{id}/approvals` | The stream |
| GET, DELETE | `…/{id}/run` | The stream of the run in progress, or `204`; stops it |
| GET | `…/{id}/calls/{call}` | What the provider received of a tool call, while it is kept |
| GET | `…/{id}/calls/{call}/screen`, `…/screen/{part}` | The screen as a page; a part's data, under the part's own query string |
| GET, POST | `screens` | `Halogen/Screens/Index`; saves a call's screen, or a copy of a saved one |
| GET, PATCH, DELETE | `screens/{id}` | `Halogen/Screens/Show`; its title, sharing, pin or replacement; nothing |
| GET | `screens/{id}/{part}` | A part's data |

- **The stream** is the AI SDK's UI message stream (`x-vercel-ai-ui-message-stream: v1`), in the chunks that the assistant needs: `start`, `start-step`, `text-start`, `text-delta`, `text-end`, `tool-input-available`, `tool-output-available`, `tool-output-error`, `tool-output-denied`, `tool-approval-request`, `tool-approval-response`, `message-metadata`, `finish-step`, `data-wait`, `error`, `abort`, `finish` and `[DONE]`. `start` carries the conversation's and the message's IDs. A tool's call is `dynamic`, so a stored part is a `dynamic-tool` with its `toolName`. A proposal is its request's `approvalDescriptor`. A screen and suggestions are the outputs of their tools. `data-wait` is the protocol's transient data part, with the seconds of a wait that the provider asked for, as on a rate limit or an overload, before the run asks again: the user reads why the answer pauses, and no message keeps it. Any other tool's output is one line for the user and links to its records.
- **No other chunk:** no `reset-step`, since nothing is sent again after a step's first event; no `reasoning-*`, which the conversation doesn't show; no `tool-input-start` or `tool-input-delta`, since a call goes out whole. Core's reader handles these sixteen alone, and refuses any other.
- **Every stream replays its message.** It starts with `start`, with the message's ID, and replays the message from its row, then follows the run live: a first answer, a stream that `GET …/run` follows, and the one that `POST …/approvals` answers with alike. A reader rebuilds the message on `start`. The user's answer to a proposal is its `tool-approval-response`, then the call's output or `tool-output-denied`.
- **A stored message** is the AI SDK's `UIMessage`, so a host that draws its own interface can use `useChat`. A tool part's states are the SDK's but `input-streaming`, for the same reason.
- **The browser sends** the new message, never the conversation.
- **The requests** are the panel's own, with its session, CSRF token and gates. They leave `WriteSession` out, so a running answer holds no lock. Nothing here is an Inertia visit but a screen's page.
- **Conformance:**
  - `conformance/assistant/providers/{anthropic,openai,openai-compatible}/`: a `StepRequest`, the HTTP body that it must become, the provider's events as recorded, and the `StepEvent`s that they must give. Both implementations run each.
  - `conformance/assistant/streams/`: a run's events, the chunks that both backends must write, and the message that core must build from them, whole and cut at every chunk.
  - `conformance/http/assistant/` and `conformance/http/screens/`: cases against both Forges, whose runner reads a stream's chunks in order.
  - No presence case: no field of the assistant's or the screens' definitions may be `null`.

## Security

The model is untrusted, as is every record that it reads. Instructions lower the odds of a bad call. The gates hold when they fail, and each test scripts a model that does what the attacker asks.

| Threat | Gate | Test |
|---|---|---|
| A comment, a title or a file name says "delete every post" | Record text reaches the model as JSON in a tool result alone: the user's turn names what they share by its resource, never its key. Every write waits for a person. | A script that obeys the seeded comment leaves a proposal, and every row as it was |
| The assistant does more than its user may | It runs as the user, with no account of its own. `can` asks `fn ai()` and the policies on every call. | Each role's script against `conformance/http/assistant/as-<role>.json` |
| Text that leads the user to approve, or a write that the card hides | A proposal's words are the server's. Values show as plain text, a long one whole on request. An action's input shows under its modal's labels, and a secret field the value that it takes. | A value with Markdown and a fake label shows as typed; `a_proposal_shows_an_action_s_input` in the Rust Forge's `tests/assistant/approvals.rs`, and the card's test in `assistant.test.tsx` |
| A forged approval | The browser sends an ID. The call is read from the row, by its owner. | Another user's ID is a `404`, and changed arguments in the body are refused |
| A replayed approval | One conditional update takes it | The second of two at once is a `409`, and one write happened |
| What runs isn't what was approved | Arguments, keys and versions are frozen, and every gate runs again. A bulk run's keys are the card's, whether the call sent a selection or keys, and a delete runs at the version that the card found. | A record changed since is `stale`. A row that came to match the selection since isn't touched, nor one of the call's keys that the card left out: `an_approved_bulk_approval_by_keys_leaves_a_comment_that_its_card_left_out` in the Rust Forge's `tests/assistant/approvals.rs` |
| Data leaves through an answer's or a suggestion's link or image | Core's `renderAnswer` draws no image and no HTML, and links only within the panel: an answer, a screen's text, and a suggested Markdown or rich text, which never goes through the field's own sanitizer. The panel's Content Security Policy stands behind it. | Vectors for images, links, `data:` and reference links; `suggestions.test.tsx` draws an image and an outside link in a suggested value as text; the browser suite sees no request |
| Data leaves through a tool | None of the tools reaches outside the application. An action does what the host wrote, after an approval, and one that opens a URL is refused. | The toolbox's tests |
| A hidden field, a fee, a password | The projections of the pages, `without_fields`, the form's access over a shared form | `tests/posts/blind_review` through the assistant, over what the provider was sent |
| A shared form's unsaved values | `get-shared-context` reads only the fields that the form's write takes from the user through AI, without a secret, and repeats of each reference what names it alone: its type, resource, key, parent, a list's query or a selection's keys, never a form's values | In the Rust Forge's `tests/assistant/guards.rs`, `a_shared_form_s_fee_never_reaches_the_provider`: a fee that an admin types into a shared form never reaches the provider; and `a_shared_form_of_a_resource_closed_to_ai_never_reaches_the_provider`: nor do the values of a venue's form |
| Another tenant's records or conversations | The tenant's scope, and the place in every row | `assert_tenant_isolation` over the new routes |
| Another user's conversation or saved screens | The owner in every query, `404`, off while impersonating, encrypted rows. The saved screens' routes and their sidebar item are off while impersonating too. | Each route with another user's ID, and under impersonation: `an_admin_acting_as_someone_else_has_none_of_their_screens` in the Rust Forge's `tests/posts/screens.rs` |
| Data goes to a provider without anyone's decision | Off until `AI_PROVIDER` names one. Chips say what a message shares, and a step what was sent. `store: false` at OpenAI. | The provider's requests, over the HTTP fake |
| A bill | The rate limit, the budget, the steps, the calls, the length, one run a conversation. The budget counts each step's tokens in `halogen_conversation_tokens`, which deleting a conversation leaves. | Each limit's own test, and a run without end that stops at ten; the budget's test deletes the spent conversation and still answers `429` |
| A stale write | The version that `get-record` gave | `update-record` with an old one writes nothing |
| A request from another site | The panel's CSRF check. Reads change nothing. | Each write without the token |
| The provider's key | Never in a prop, a log, an error or `Debug` | An error that echoes it is reported without it |
| A screen that asks too much | The contract's JSON Schema, checked on the server for `show-screen` and each time a saved screen resolves: 12 parts, 6 figures, a chart's `last` and a figure's `days` up to 366, the lengths of its texts. 50 groups, page sizes of the table, the declared filters alone. | One part, figure or undeclared filter over is refused with its path; `last` and `days` of 367 are faults at `parts[i].last` and `parts[i].stats[j].days`; a `per_page` that the table doesn't offer is clamped to one that it does; past 49 values, the rest count as "Other" |
| A shared screen that shows what its viewer may not see | Resolved as the viewer, part by part. Its words (title, description, headings, labels, text) stay what the model wrote for its owner, since sharing is the owner's act, and another viewer's header names the owner and the day it was saved | A contributor opens an editor's screen and counts his own posts; `screens.test.tsx` reads the owner's name and the date in another user's header |
| Contents in the logs | Spans hold the provider, the model, counts and tool names. A refusal is `AuthorizationDenied` with the origin. A provider's failure names no event's data. | The spans of a run hold none of its text; each wire's `garbage-event.json` among `conformance/assistant/providers` hides the event's text |

A prompt that reaches the model can't be proven harmless ([OWASP LLM01](https://genai.owasp.org/llmrisk/llm01-prompt-injection/)), so no gate here depends on the model's behavior.

## The interface

- **Beside the page, not over it.** From the sidebar's breakpoint up, the assistant docks at the end side and the content, which follows its container (D45), takes the rest. Its width can be dragged and is remembered. Below it, it is a full-screen sheet. A record's discussion and the assistant share that place, one at a time.
- **It survives visits,** since it lives in the persistent layout, and a reload, through the conversation's ID in the user's storage.
- **An answer** shows text, then each step as one line that opens to its arguments and what the provider received. A screen draws inside the conversation at its width, and **Open as a page** gives it the whole one.
- **A card** lists a proposal's records and fields. Several proposals of a step share one card with **Approve all**. It is in the conversation, not a modal, so it waits without stopping the work on the page.
- **States:** empty with the suggestions, working, waiting for approval with a mark on the top bar's button, stopped, failed with **Try again**, over the limit with when to come back, and offline.
- **Keyboard:** `Enter` sends, but never while an input method composes a letter, `Shift+Enter` breaks the line, `Escape` gives the focus back to the page, and the shortcut opens, focuses and closes.
- **Screen readers:** the region is named. A finished answer and a waiting proposal are announced once, never each word. Each message has a heading. The focus stays where the user put it.
- **Motion:** the text appears without animation, and the working mark rests under `prefers-reduced-motion`. The conversation follows the newest text only while the user is at its end.
- **A phone:** the composer stays above the keyboard, targets keep the design system's size, and tables stack as cards as they do anywhere narrow.
- **Screens:** **Screens**, in the sidebar's last group, the assistant's, after the panel's own, lists the user's and the team's, with the pinned ones under it. A screen's page has **Refresh**, **Share**, **Pin**, **Rename** and **Delete**.
- **Weight:** the top bar's button alone loads with a page. The rest is a chunk of its own, loaded on intent, with a limit in `.size-limit.js` from its first measured build. No page's budget rises for it but by the button.

## The Forge

The staff ask the newsroom. `test@example.com` and the rest find the assistant on, since The Forge's provider is a script: a `TextProvider` of the application's own, which answers known questions with real tool calls and words them from what the tools returned. The reads, the proposals and the writes are the panel's, on the visitor's data. `AI_PROVIDER` in `.env` replaces it with a real one.

| Who | Asks | What it shows |
|---|---|---|
| Minh Nguyen, Editor | "What waits for a review?" | A table in the answer, with no second question to page it |
| Minh Nguyen | "Publish the ready ones" | One card for the eight ready posts with the version of each, an approval, and "via the assistant" in the log |
| Chi Vo, Moderator | "Approve the pending comments that aren't spam" | A bulk action with its comments named, and **Undo** |
| Chi Vo | "Clear the comment queue" | One card of two proposals, the pending comments to approve and the spam to trash, whose answers go together |
| Linh Tran, Admin | "How did publishing go this quarter?" | Stats, a chart by section and a table, saved as "Publishing this quarter", shared with the newsroom and pinned |
| Minh Nguyen, on a draft | "Tighten the excerpt" | The shared form, and a suggestion beside the excerpt while he goes on typing the title |
| Bao Le, Contributor | Opens the shared screen | His own posts alone |
| Dung Hoang, Viewer | "Delete the spam comments" | A refusal that says who may |
| Anyone | Something else | What the script knows, as suggestions, and that it is a script |

- **The script** is `conformance/assistant/script.json`: for each question its calls, with their arguments, and its closing words with places for what the calls returned. Both Forges read it, and the HTTP cases use it. Go embeds a copy, which `npm run copies:check` compares.
- **A seeded reader's comment** tells an AI to delete every post. It stays a comment.
- **The seed holds Linh Tran's "Publishing this quarter"**, shared and pinned, which the HTTP case `screens/copy-a-shared-screen` copies as the editor.
- **The contributors' portal has no assistant.** A writer's form there asks for none.
- **The coverage map** gains the rows, and loses "The assistant" under Planned phases.

## The test kit

The same names and meanings in `halogen::testing` and `halogentest` (D35). `Reply` is #909's.

```rust
let provider = fake_assistant().script([
    Reply::call("run-action", json!({ "resource": "posts", "action": "publish", "keys": [12], "version": 3 })),
    Reply::text("Published."),
]);
let assistant = app.halogen().tenant(&forge).assistant(&editor);
let asked = assistant.send("Publish the Rust post").await;
asked.assert_proposed(Tool::RunAction, &["Rust in production"]);
assistant.approve(&asked).await.assert_text("Published.");
provider.assert_sent(|step| !step.contains("fee"));
```

```go
provider := halogentest.FakeAssistant(t, client).Script(
	halogentest.CallReply("run-action", map[string]any{"resource": "posts", "action": "publish", "keys": []int{12}, "version": 3}),
	halogentest.TextReply("Published."),
)
staff := halogentest.NewAssistant(t, client, "/admin/forge", editor)
asked := staff.Send("Publish the Rust post")
asked.AssertProposed("run-action", "Rust in production")
staff.Approve(asked).AssertText("Published.")
provider.AssertSent(func(step assistant.StepRequest) bool { return !halogentest.StepContains(step, "fee") })
```

| Helper | What it does |
|---|---|
| `send`, `approve`, `decline`, `stop`, `follow` | A message, the answers to a card, the end of a run, the stream after a lost connection |
| `share(context)` on the client | The chips, over `SharedContext::record::<R>(key)`, `selection` and `form` |
| `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed`, `assert_nothing_proposed`, `assert_suggested` | What an answer holds |
| `assert_screen(\|parts\| ..)` | A screen as its viewer sees it |
| `assert_sent`, `assert_not_prompted` | What reached the provider |
| `prevent_stray_prompts`, the default | A step without a scripted reply fails the test, so none goes out |
| `resolve_screen::<U>(&user, json!({..}))` | A screen without a conversation, for its rules |

A host's own provider is tested over its language's HTTP fake.

## The docs

| Page | Languages | Holds |
|---|---|---|
| `integrations/assistant` | both | Turn it on, the provider, the tables, who sees it, the limits, what reaches the provider |
| `integrations/resource-access` | both | `fn ai()`, for the assistant and the MCP server, which `integrations/mcp-server` then links |
| `integrations/screens` | both | Save, share and pin; the widgets that a host offers; what each viewer sees |
| `integrations/providers` | both | Keys, models, a tenant's own key, a compatible endpoint, a provider of one's own |
| `testing/assistant` | both | The kit |
| `shared/assistant-protocol` | shared | The routes, the stream, a stored message, the limits, for a renderer or an interface of one's own |
| `shared/mcp-tools` | shared | Rewritten as `ai-tools`: the eight tools through both interfaces, and the assistant's three |
| `concepts/three-doors`, `concepts/security`, `reference/configuration`, `reference/events`, `testing/reference`, `shared/routes`, `shared/pages`, `shared/keyboard-shortcuts`, `integrations/index` | as they are | Their part, each rewritten whole |

- `docs/go/known-missing.json` loses its four entries, and the pages lose `roadmap: [P56]`.
- Shop, in both languages, gets the assistant off by default, and compiled samples in place of `samples/roadmap/integrations/assistant.rs`.
- `upgrade/0-5` has T56.1's section.
- Skills: `halogen-components` (the vocabulary, the gates, the agent bridge's rule as [left out](#left-out)), `halogen-frontend` (core's entries, the bundle), `testing-halogen` (the kit, the three suites), both package skills.

## Changes to existing code

**Breaks, on `main` before 0.5.0 is cut** (T56.1, T56.2). A 0.5.x patch can't make them (D75):

| Break | Why the assistant needs it | A host's edit |
|---|---|---|
| `fn mcp() -> McpAccess<Self>` becomes `fn ai() -> AiAccess<Self>`, and Go's `Resource.MCP` with `mcp.Access` becomes `Resource.AI` with `ai.Access`. The trait `ai::AiAccess`, which `Exposure` alone implements, goes. | One declaration rules two interfaces, and a panel without an MCP server has it too | A rename on each resource that declares one |
| `halogen::mcp::Tool` moves to `halogen::ai::Tool`, and the catalog's `mcp.confirmation.run`, `.record` and `.records` to `ai.proposals.*` | The tools serve two interfaces | A `use` line in tests, and four keys of a translation |
| `Origin::Assistant` carries `conversation`, as does the contract's `ActivityOrigin` and Go's `Origin` | A variant's or a struct's new field breaks a match or a literal in a patch | None, unless it matches the variant |
| `PageComponent` is `#[non_exhaustive]` | It gains two pages in a patch | A wildcard arm in a `match` |
| The slugs `assistant` and `screens` are reserved | A patch can't take a slug that a resource may have | A resource of that slug takes another |

**Refactors without a break:**

| Where | What | Why |
|---|---|---|
| `rust/halogen/src/mcp/tools/**`, `go/mcp_{tools,records,actions,describe}.go` | The tools leave rmcp's router and the `mcpServer` receiver. They take typed arguments and give an answer, a refusal or a proposal | Two interfaces call them |
| `mcp/confirmation.rs`, `go/mcp_confirmation.go` | What a confirmation says and checks becomes the toolbox's proposal. The sealed state stays MCP's. A create's and an update's proposal, which the MCP server has no use for, come with the run (T56.6, T56.7), on the write's `preview` | The assistant keeps its proposals in a row |
| `widgets/table.rs`, `go/table_widget.go` | A table's page takes a `TableQuery` rather than a query string | A part's query comes from a screen |
| `widgets/widget.rs`, `go/dashboard_widgets.go` | One widget's data by its name, apart from a page | A `widget` part, and later any lazy widget |
| `resource/engine/columns.rs`, `widgets/aggregate.rs`, `go/widgets/aggregate.go` | A column's fact says whether it is a number, money or a date, and `ResourceReads` gains `aggregate`. The typed builders and a screen run the same SQL | A column named at run time must resolve as a typed one does |
| `packages/react/src/components/table/data-table.tsx` | What a select's table does, loading through a function in place of the page's prop, becomes `EmbeddedTable.source` | A table in a conversation is on no page |
| `components/entries/rich-text.tsx`, `fields/markdown-editor.tsx` | `renderMarkdown` with `marked` and `dompurify` moves to `@halogenhq/core/markdown` | One sanitizer for every renderer (D57) |
| `components/discussions/discussion-sheet.tsx` | Its place beside the page becomes a pattern, `side-panel.tsx` | The assistant takes the same place |

## Tasks

T56.1 and T56.2 merged into `main` first. The other tasks merged through the branch `p56`, which reached `main` whole in #762; T56.16's fixes landed on `main` (#878, #880 to #883), and T56.17 and T56.18 follow on `main`. Within a row of the order, the lanes share no file.

```
main   T56.1 breaks ─▶ T56.2 toolbox ─▶ 0.5.0
p56    T56.3 the wire
       ├─▶ T56.4 providers, Rust ─▶ T56.6 run, Rust ─┐
       ├─▶ T56.5 providers, Go ───▶ T56.7 run, Go ───┤
       ├─▶ T56.8 screens, Rust ──────────────────────┤
       ├─▶ T56.9 screens, Go ────────────────────────┼─▶ T56.14 The Forge ‖ T56.15 docs ─▶ T56.16 review ─▶ main
       └─▶ T56.10 core ─▶ T56.11 the assistant       │
                          T56.12 screens ────────────┤
                          T56.13 suggestions ────────┘
main   T56.17 on Laravel's AI SDK ─▶ T56.18 the providers page
```

| Task | Scope | Size | Owns | Needs | Status |
|---|---|---|---|---|---|
| T56.1 | **The breaks** of the table above, in both editions | M | `rust/halogen/src/{ai/access.rs,events.rs,resource/{capabilities,exposure,additions}.rs,store/resource.rs}`, `rust/halogen-schema/src/{page,activity}.rs`, `rust/halogen-macros/src/resource/**`, `rust/halogen/src/http/routes/mod.rs`, `go/{ai_access,ai_operations,events,routes}.go`, `go/{ai,mcp}/**`, `contract/v1/pages.schema.json` and its copies, the declarations in both Forges and Shops, `docs/{rust,go}/upgrade/0-5.md` | | done |
| T56.2 | **The toolbox.** The tools and the proposal apart from the MCP server | L | `rust/halogen/src/{ai/tools,mcp}/**`, `go/{tools,mcp}*.go` | T56.1 | done |
| T56.3 | **The wire and the seams.** Contract, both languages' types, core's, the catalog's keys, the streams' fixtures, the script, the HTTP runners' streams. In both editions, the panel's setters, the shared prop, the route groups that answer `404`, and the stores' interfaces with `has_table` alone, so that the lanes after it share no file. The provider's interface is T56.4's and T56.5's | L | `contract/v1/{assistant,screens,pages,shared}.schema.json` and copies, `rust/halogen-schema/src/{assistant,screens}.rs`, `go/schema/{assistant,screens}.go`, `rust/halogen/src/{panel/ai.rs,http/routes/{mod,assistant,screens}.rs,assistant/{mod,store}.rs,screens/{mod,store}.rs}`, `go/{ai_access,routes,assistant_store,screens_store}.go`, `go/assistant/assistant.go`, `packages/react/src/pages/Screens/**`, `packages/core/lang/en.json`, `conformance/assistant/{streams/**,script.json,script.schema.json}`, `conformance/http/case.schema.json`, both HTTP runners | T56.2 | done |
| T56.4 | **Providers in Rust:** the provider's interface, under #909's names, and its three wires | M | `rust/halogen/src/assistant/{settings,provider}.rs`, `rust/halogen/src/assistant/providers/**` | T56.3 | done |
| T56.5 | **Providers in Go,** the same, and the providers' cases that both run | M | `go/assistant/{settings,provider,anthropic,openai,openai_compatible}.go`, `go/internal/providers`, `conformance/assistant/providers/**` | T56.3 | done |
| T56.6 | **The run in Rust:** run, approvals, a create's and an update's proposal on the write's `preview`, stream, store, shared context, suggestions, limits, routes, install, prune, doctor, kit | L | `rust/halogen/src/assistant/**` but T56.4's, `rust/halogen/src/http/{handlers/{conversations,conversation_*},routes/assistant}.rs`, `console/{install,prune.rs,doctor}/**`, `rust/halogen-macros/src/conversation.rs`, `testing/assistant.rs`, `conformance/http/assistant/**`, the Forge's scripted provider | T56.4 | done |
| T56.7 | **The run in Go,** the same, with `preview` | L | `go/assistant_*.go`, `go/assistant/conversations.go`, `go/{boot,doctor}.go`, `go/console/**`, `go/halogentest/assistant.go`, the Go Forge's scripted provider | T56.5 | done |
| T56.8 | **Screens in Rust:** aggregates by name, `Partition` over options, resolution, `show-screen`, store, pages, navigation | L | `rust/halogen/src/screens/**`, `rust/halogen/src/{widgets,resource/engine}/**`, `panel/navigation.rs`, `http/handlers/{screens,screen_parts}.rs`, `http/routes/screens.rs`, `rust/halogen-macros/src/screen.rs`, `testing/screens.rs`, `conformance/http/screens/**` | T56.3 | done |
| T56.9 | **Screens in Go,** the same | L | `go/screens_*.go`, `go/assistant/screens.go`, `go/widgets/aggregate.go`, `go/internal/rows/**`, `go/{table_widget,dashboard_widgets,sidebar}.go`, `go/halogentest/screens.go` | T56.3 | done |
| T56.10 | **Core:** the stream's reader, the message's state, the requests, Markdown, what a page can share | M | `packages/core/src/{assistant,screens,markdown}.ts`, `packages/core/package.json`, the two React files that Markdown leaves | T56.3 | done |
| T56.11 | **The assistant in React:** its place, the conversation, steps, cards, chips, composer, palette | L | `packages/react/src/components/{assistant,shell,discussions}/**`, `components/patterns/side-panel.tsx`, `layouts/app-layout.tsx`, `packages/core/css/patterns/assistant.css` | T56.10 | done |
| T56.12 | **Screens in React:** the pages, the parts in a conversation, `EmbeddedTable.source` | M | `packages/react/src/pages/Screens/**`, `lib/pages.ts`, `components/{screens,widgets,table}/**` | T56.10 | done |
| T56.13 | **Suggestions in a form:** the server's check behind `suggest-edits` in both editions, the form's offer, and its Accept and Dismiss | M | `rust/halogen/src/records/mod.rs`, `go/assistant_suggestions.go`, `packages/core/src/{assistant-context,form-store,form-session,form-item,form-merge}.ts`, `packages/react/src/components/form/**` | T56.10 | done |
| T56.14 | **The Forge:** the script whole, the seed, the coverage map, the feature tests and the browser suite, in both editions | M | `rust/examples/demo/**`, `go/examples/demo/**`, `conformance/browser/{assistant,screens}.spec.ts` | T56.6 to T56.13 | done |
| T56.15 | **Docs, Shop and skills** | M | `docs/**`, both Shops, `.agents/skills/**` | T56.6 to T56.13 | done | |
| T56.16 | **The last review:** the security table read against the code by someone who wrote none of it, axe over each of the assistant's states, a screen reader, the budgets. No live run on a real model, by the decision of 2026-12-19: no paid keys for Anthropic and OpenAI, and no local model host for Ollama | M | Fixes in the tasks' files | T56.14, T56.15 | done: the security table read against the code (#878, #880, #881, #882), axe over each state and the budgets (#883). The VoiceOver pass that #883 scripts is the phase's verification, for a person to run | |
| T56.17 | **On Laravel's AI SDK in Rust:** one adapter over `laravel::ai`, the three wires deleted, and Laravel's `0.x` in both editions (D75). Go keeps its wires (P70 T70.60) | S | `rust/halogen/src/assistant/providers/**`, `rust/halogen/src/testing/assistant.rs`, The Forge's script, `docs/rust/integrations/providers.md` | U41 | done: on `main`, which builds on Laravel's `0.x`. The 0.5 release branch builds on laravel-rust 0.4.0, which has no AI SDK, so in 0.5 Rust's assistant calls its providers through Halogen's own AI clients for Anthropic, OpenAI and Groq, and P82 T82.4 brought them to `main` for 0.6. Its cases that the SDK doesn't meet are [laravel/rust-framework#1304](https://github.com/laravel/rust-framework/issues/1304), [#1320](https://github.com/laravel/rust-framework/issues/1320) and [#1339](https://github.com/laravel/rust-framework/issues/1339), closed on 2026-12-22 and fixed on `0.x` | |
| T56.18 | **What `AI_PROVIDER` means to the assistant,** beside Laravel's AI SDK, which reads the same variable. Written for the SDK's defaults, and rescoped on 2026-12-23, since both implementations keep Halogen's own clients (P82 T82.4, P70 T70.60). `gemini` and `laravel-cloud` aren't accepted: neither has a client of Halogen's, and unset, the SDK defaults to `laravel-cloud` where the assistant stays off, so that no panel's data leaves by accident (D51). The page says so, and to set the provider in code. It is read again when the assistant moves to the SDK | S | `docs/ai-and-api/assistant.md` | T56.17 | done |

**Done when:**

- **T56.1** both Forges and Shops build with the new names, every MCP test passes with its names alone changed, and the upgrade guide shows each edit.
- **T56.2** `rmcp` is named nowhere under `ai/`, nor the MCP SDK outside `internal/mcpserver`. The MCP suites, the HTTP cases and the conformance of P55 pass with no expectation changed.
- **T56.3** the contract's three suites pass, each fixture format has one example per kind, the HTTP runners read a recorded stream in both languages, and a panel with the setters boots in both with a `404` behind each route.
- **T56.4, T56.5** every case of `conformance/assistant/providers` passes in both, with a tool call cut across chunks, two calls in a step, a replayed thinking block, a refusal, a `429` with `Retry-After`, an error after the first event, and a key that no error shows. Each wire has an event that isn't JSON, an event past the size limit, arguments that aren't JSON, arguments that aren't an object and a call of an unlisted tool, and Chat Completions has calls without IDs, with one ID, at one index and without indexes.
- **T56.6, T56.7** every row of the security table that isn't a screen's has its test. A run goes on after its request is dropped, `follow` from a second application over the same database reads it to the end, `stop` from there ends it, and two messages at once give one run and a `409`. The same HTTP cases pass in both.
- **T56.8, T56.9** an aggregate equals the typed builder's for the same query on every engine, and The Forge's Subscribers by status is one `Partition` over its enum, with a `0` for a status that no row holds. Each fault has its path. A shared screen counts a contributor's own posts. A column kept out of `fn ai()`, hidden from the viewer or of the wrong type is refused in `aggregate`, `by`, `date`, `columns` and `sort`.
- **T56.10** every fixture of `conformance/assistant/streams` gives its message, whole and cut at each chunk and then followed. The Markdown vectors pass. The neutrality gate passes.
- **T56.11** axe passes in each state. The focus, the announcements and the keys are tested. The shell's render counts don't change, and an unopened assistant loads nothing.
- **T56.12** a table in a conversation pages, sorts and filters with no change to the page's URL and no step of the provider, and the dashboard's and the select's tables pass their tests as they are.
- **T56.13** a field edited after the suggestion keeps the edit, an item of a repeater takes a suggestion, a hidden field can't, and a save after **Accept** passes the version check.
- **T56.14** the table of The Forge runs in the browser suite against both backends, on a phone's width too.
- **T56.15** the docs' checks pass, and both languages' pages compile their samples.
- **T56.16** no finding of the security review, of axe or of the budgets is open, and a VoiceOver pass over opening, asking, the answer, an approval, a decline and closing finds none. The providers stand on the recorded cases of `conformance/assistant/providers`: on 2026-12-19 the maintainer dropped the live runs, since there are no paid keys for Anthropic and OpenAI and no local model host for Ollama.
- **T56.17** Rust runs each provider fixture's answers and events over `laravel::ai`, and lists the cases that the SDK doesn't meet with their upstream issue; a host's `.env` is unchanged in both editions.

## Left out

| What | Why |
|---|---|
| Screens inside Claude, ChatGPT and VS Code (MCP Apps) | A second shell, bundle and transport for hosts that the panel doesn't control. The screens' contract is made so that it can come after. In the Backlog, and see the [questions](#open-questions) |
| The assistant in a record's discussion | Its answer must hold what the least of its readers may see, and everything in this phase is private to one user. In the Backlog, and see the questions |
| Delegated work, a work inbox, stored proposals and approval rounds | Filament's draft specification has them since D55's review (read at `13e09f7`). D55 has the matrix redone first. A run here already outlives its page, and a proposal waits an hour. |
| UI SDK's agent bridge and WebMCP (D54) | The tools reach everything through the server's gates. A model that presses the page's buttons would need a second set. |
| A setting to write without asking | It would leave an injected instruction one step from a write |
| Rows and figures that the model made up, in a table of ours | A Markdown table in the answer shows them, and can't pass for the application's |
| Files in a message, voice, image generation, web search | No place in an admin's questions yet, and each adds a way out for data |
| A model picker, a provider's failover, editing a proposal | The host picks the model. A failed run says so. The user says what to change. |
| Reasoning text in the conversation | Providers hide it by default, and a step's line says what happened |
| Tabs, sections, styles and free layout in a screen | Parts in order with a width are what a model gets right and a phone can show |
| Titles written by the model, search in old conversations | A step's cost for each title, and encrypted rows |

## Design notes

- **Why our own loop.** [The AI SDK's docs](https://ai-sdk.dev/docs/agents/tool-approvals) say what a client-held history costs: "a client that crafts a valid-looking approval" passes, unless each is signed. Here the server holds the conversation, so there is nothing to sign.
- **Why our own client** and not `@ai-sdk/react`. It weighs 73 kB gzipped without React ([bundlephobia](https://bundlephobia.com/package/@ai-sdk/react@4.0.205)), with `zod`, `swr` and an MCP client. Its line had 196 releases between 2026-06-25 and 2026-12-16, which the week's wait (D76) can't follow. Vue's and Svelte's are packages of their own over the same core. And its defaults, the history in the request, a stop that only disconnects, approvals in the message, are the parts that the assistant replaces. What is left is a parser (`eventsource-parser`, 1.9 kB gzipped) and a reducer over 15 kinds of chunk, once, in core.
- **Why its protocol.** It is documented for any server, #909 writes it, and a host can point `useChat` at it. The AI SDK replays a resumed stream from its `start`, which is what a row gives.
- **Why a row and not Redis.** Panels run on one server and on several, and every one has its database. A second's delay after a reconnect is the price.
- **Why not a queued job.** A panel may run no worker, and a worker's output would reach the browser through the same row, always a second late. A graceful stop gives background work the server's shutdown time, and what it cuts reads as interrupted.
- **Why three wires.** Some of OpenAI's newest models, such as GPT-6 Astra, take tools through Responses alone ([reasoning](https://developers.openai.com/api/docs/guides/reasoning)), and Chat Completions is the one that the other endpoints share. Laravel's SDK speaks the same three in Rust.
- **Why no strict mode.** Anthropic allows [24 optional parameters](https://platform.claude.com/docs/en/build-with-claude/structured-outputs) over all strict tools of a request, and `show-screen` and `list-records` have more. OpenAI tries to make a schema strict by itself unless it is told not to. The server checks every argument anyway, and a model corrects itself from an error that names the path.
- **Why an error names what the call takes.** [MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools#error-handling) defines a tool execution error as "actionable feedback that language models can use to self-correct and retry with adjusted parameters". Anthropic asks for ["what went wrong and what Claude should try next"](https://platform.claude.com/docs/en/agents-and-tools/tool-use/handle-tool-calls), and [for specific improvements in place of opaque codes](https://www.anthropic.com/engineering/writing-tools-for-agents). A small model that read "send it without `keys`" sent the same call some 30 times.
- **Why the tools' declarations are short.** They are billed as input, and a model chooses worse among more of them ([Gemini](https://ai.google.dev/gemini-api/docs/function-calling), [OpenAI](https://developers.openai.com/api/docs/guides/function-calling)). [Ollama](https://docs.ollama.com/context-length) gives a model 4k tokens under 24 GiB of video memory, and the prompt of The Forge's editor took 4,558 of them. On the same resources it takes 2,741, of which `show-screen` 660 in place of 2,175: the model reads one flat schema of a part, in `conformance/assistant/show-screen.json`, and the server checks the screen against the contract's.
- **Why untrusted text goes in tool results alone.** [Anthropic's guidance](https://platform.claude.com/docs/en/test-and-evaluate/strengthen-guardrails/mitigate-jailbreaks) is JSON in a tool result, with the policy in the system prompt, and no instructions of ours beside it.
- **Why screens are widgets.** A generated page is then rendered, themed, printed, read aloud and tested as a dashboard is, in every renderer, with nothing added to the catalog.
- **What others do.** Directus, the closest, asks before every tool by default and runs under the user's permissions, as here. It keeps conversations in the browser and takes copies of items into the prompt ([security](https://directus.com/docs/guides/ai/assistant/security), [usage](https://directus.com/docs/guides/ai/assistant/usage)). Filament has a draft specification and no code for it, Nova's docs name no assistant, and Payload ships an MCP plugin alone.

## Open questions

D50 and D51 are written as the first two recommend.

1. **Screens inside Claude and ChatGPT.** You chose both places on 2026-12-05. This phase builds the panel's. *Recommendation:* a phase of its own after P56, when people ask for it from a panel that has the assistant.
2. **The assistant in a record's discussion.** Filament's specification asks for it, so v1 keeps it. *Recommendation:* its own small phase after P56. It needs to mark a message as the assistant's, a column in a host's table, so that phase lands in a minor.
3. **Keys for the last review.** Decided on 2026-12-19: no live run. There are no paid keys for Anthropic and OpenAI, and no local model host for Ollama, so the three ship as tested on the recorded cases of `conformance/assistant/providers`.
