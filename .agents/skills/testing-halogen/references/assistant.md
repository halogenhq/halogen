# The assistant's suites and the development server

Neutral data that every backend and core read, and the scripted provider of a feature test.

## The assistant's suites

The assistant's run, its providers and The Forge's script each have neutral data, which every backend and core read.

### Stream cases

A file of `conformance/assistant/streams/`, in the format of its `case.schema.json`, gives a run's `events`, the `chunks` that a backend writes of them as the AI SDK's UI message stream, and the `message` that core's reader builds of the chunks.

- **Rust** writes the chunks in `assistant::transcript`'s tests, **Go** in `TestARunWritesTheChunksAndKeepsTheMessageOfEachStreamCase` and **PHP** in `tests/Assistant/TranscriptTest.php`.
- **Core** reads them in `assistant-stream.test.ts`, whole, and again after losing the stream at each chunk and following it from its `start`.
- **The contract's suite** checks every chunk against `MessageChunk` and every message against the contract.

A change to what a run streams starts with its case. A chunk that the wire lacks fails every suite.

### Provider cases

A directory of `conformance/assistant/providers/` holds one wire's cases: `anthropic` for the Messages API, `openai` for the Responses API and `openai-compatible` for Chat Completions. A case builds the provider from `provider`'s settings, gives it `request`, and expects it to send `sends` once for each of `answers`, which the implementation's HTTP fake gives in order. The provider then gives `events`, and fails with `error` when the case has one.

- **Rust** runs them in `assistant::providers`' tests, **Go** in `TestEachWireAnswersItsCases` of `go/assistant` and **PHP** in `tests/Assistant/ProviderTest.php`.
- **`limits.json`** holds the attempts, the idle time and the largest event that every implementation's constants must equal. An answer's event takes `padding` to pass the last.
- **A key** never shows in an error, a log or `Debug`: each wire's `key-hidden.json` holds it.

Write a case from the provider's documented wire, never from what an implementation sent.

### The script

`conformance/assistant/script.json` is The Forge's scripted provider: for each question, its steps' calls and words, where `{n/pointer}` reads the `n`-th call's output, `*` takes each item of a list, and `$each` maps a list to an object. `script.schema.json` describes it, and the contract's suite validates it and each `show-screen` input in it. Its words are English, which each Forge translates through its lang files.

- The Go Forge embeds a copy in `admin/script.json` and the PHP Forge reads one in `resources/assistant/script.json`, which `npm run copies:check` compares.
- The HTTP cases of `assistant/`, the browser's `closing()` and each scripted provider's unit tests read it. A change to a question's words, or to the questions, changes the cases that list them in the same commit.

## The development server

`conformance/dev-mcp/cases.json` holds calls of `halogen:mcp`'s tools on The Forge's seed, in the format of `cases.schema.json`. A case has a `tool`, its `arguments`, and the `answer` or the `error`, matched with `$any`, `$absent`, `$etc` and `$contains`. Its `persona` fills the argument `as` with the key of the staff member who first took that role. `halogen::testing::DevMcp`, `halogentest.NewDevMCP` and the PHP Forge's `tests/DevMcpTest.php` run them, and check every answer against the tool's output schema in `server.json` and against the contract. A policy's method is named as its language spells it, so it differs through `go.replace`. PHP's method names are in snake case, as Rust's.

## The assistant and its screens

A test replaces the provider with a script, so it sends no request and needs no key. A step that the script doesn't answer fails the test.

- **Rust.** `app.fake_assistant().script([..])` takes a `Reply` for each step: `text`, `call`, `calls`, `step`, `failure`, with `usage` and `held`. `app.halogen().tenant(&forge).assistant(&user)` holds one conversation through the panel's routes: `share_record`, `share_list`, `share_selection` and `share_form` attach context, `send`, `approve`, `decline`, `stop` and `follow` read each stream to its end, and the answer asserts `assert_status`, `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed` and `assert_nothing_proposed`. The fake's `assert_sent` and `assert_not_prompted(text)` read what reached the provider. `app.halogen().tenant(&forge).resolve_screen(&user, json!({..})).await` resolves a screen for one viewer with no conversation, and asserts `assert_resolved()` or `assert_fault(path, message)`.
- **Go.** The same, in Go's spelling. `halogentest.FakeAssistant(t, client).Script(..)` takes `TextReply`, `CallReply`, `CallsReply`, `StepReply` and `FailureReply`, with `Usage` and `Held`, and asserts `AssertSent` and `AssertNotPrompted(text)`. `halogentest.NewAssistant(t, client, "/admin/forge", user)` shares with `ShareRecord`, `ShareList`, `ShareSelection` and `ShareForm`, then `Send`, `Approve`, `Decline`, `Stop` and `Follow`, and its answer asserts `AssertStatus`, `AssertText`, `AssertToolCalled`, `AssertToolError`, `AssertProposed` and `AssertNothingProposed`. `halogentest.ResolveScreen(t, ctx, panel, tenant, user, screen)` is Rust's `resolve_screen`, with `AssertResolved`, `AssertFault` and `AssertScreen`.
- **PHP.** `$this->fakeAssistant(..)` takes `Reply::text`, `call`, `andCall` and `failure`, with `usage` and `during`, and asserts `assertPrompted` and `assertNotPrompted`. `$this->panel('admin', $forge)->assistant()` is the conversation of the user who is logged in, in PHP's spelling of the same methods.
- **A model that obeys an attacker.** A guard's test scripts the call that a hostile record asks for, and asserts the proposal and the rows that stay, as `tests/assistant/approvals.rs` does with a comment that orders a delete.
- **What reaches the provider.** A field that `fn ai` keeps out is asserted with `assert_not_prompted`, over a tool's result, a shared record and a shared form.
