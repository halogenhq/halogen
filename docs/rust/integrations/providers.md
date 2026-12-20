---
title: Choose the assistant's provider
description: Name the AI provider that answers the in-panel assistant, its model and key, a compatible endpoint, a provider per user, or one of your own.
type: how-to
related:
  - integrations/assistant
  - integrations/mcp-server
  - concepts/security
  - testing/assistant
prerequisites:
  - integrations
roadmap: [P56]
---

The [assistant](assistant.md) answers through a provider: a model behind an API that your application chooses and pays for. Halogen asks Laravel's [AI SDK](https://github.com/laravel/rust-framework/blob/0.x/docs/ai.md), `laravel::ai`, for each step of the model, and runs the tools, the approvals and the conversation on your server whichever provider answers.

## Name the provider in the environment

Set `AI_PROVIDER` and the provider's key in your application's environment. These are the names that Laravel's AI SDK reads:

```ini {title=".env"}
AI_PROVIDER=anthropic
ANTHROPIC_API_KEY=sk-ant-...
```

| `AI_PROVIDER` | Reads | Model unless set |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: set `OLLAMA_MODEL` |

Without `AI_PROVIDER`, the assistant is off, even where a key is set and the SDK would default to Anthropic. An application that holds a key for its own features never sends the panel's records by accident. `OLLAMA_URL` is `http://localhost:11434/v1` unless set.

A value that names none of the three, or a provider without its key or model, leaves the assistant off as well, and `halogen:doctor` names the problem:

```text
AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set.
```

[`Settings`](https://docs.rs/halogen/latest/halogen/assistant/struct.Settings.html) is the configuration section that holds these variables, which your code may read too.

## Choose the model

Each provider answers with its default model, which `ANTHROPIC_MODEL`, `OPENAI_MODEL` or `OLLAMA_MODEL` replaces. In code, the SDK's `default_model` sets it on the provider's settings, as the endpoint below does.

`ANTHROPIC_BASE_URL` and `OPENAI_BASE_URL` send the requests through a gateway that speaks the same API, such as your company's proxy.

## Use a compatible endpoint

Groq, Mistral, DeepSeek, Gemini, OpenRouter, vLLM and any other endpoint that speaks Chat Completions take the SDK's `OpenAiCompatible`, from `laravel::config::ai`, with the endpoint's URL, its key and the model. `Assistant::provider` takes anything that the SDK's `provider` takes, in place of the environment's provider:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/compatible-endpoint]{meta='title="src/admin/assistant.rs"'}

Pass the assistant to the panel's `assistant`. Set the endpoint's model: a compatible endpoint has no model of its own to fall back on.

## Choose a provider for each user

`Assistant::provider_with` takes an async closure that gives the provider for the signed-in user, such as a store's own key or a model that keeps some data in the building. It runs for each message. A closure whose users get different kinds of provider returns the SDK's `ProviderTarget`, which each of them converts into:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/provider-for-each-user]{meta='title="src/admin/assistant.rs"'}

An error from the closure fails the message as a provider's failure does. `provider` and `provider_with` replace each other, and either replaces the environment's provider.

## Write a provider of your own

A provider of your own implements the SDK's `TextProvider`, whose `stream_step` streams one step of the model, and goes to `Assistant::provider` through `custom_provider`. The assistant reads three of its events:

| Event | Carries |
|---|---|
| `StepEvent::TextDelta` | A piece of the answer's text, a refusal's included |
| `StepEvent::ToolCall` | A tool call, once its arguments are whole |
| `StepEvent::Finish` | The step's text, calls, reason, tokens and the provider's own blocks, last |

This one answers every message with a notice while the store renews its contract with its provider:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/provider-of-your-own]{meta='title="src/admin/assistant.rs"'}

A provider keeps no state between steps: the assistant holds the conversation and runs the tools. It fails before its first event when it refuses the request, and an error in the stream ends the step. The [SDK's guide](https://github.com/laravel/rust-framework/blob/0.x/docs/ai.md) describes the trait and its types.

A provider that answers in another's place while that one is busy follows it with the SDK's `ProviderTarget::or`, as in `environment.or(custom_provider(Script))`. The SDK hands it a step that the first refuses before its first event as rate-limited, out of credits, overloaded or unreachable.

## How the requests go

The SDK builds and sends each request through the framework's [HTTP client](https://laravel.com/rust/docs/0.x/http-client), whose fakes see it in tests. The assistant gives it one step at a time, with each of its tools as a client tool, so that the SDK ends after the model's answer and the assistant makes the calls itself.

- **Anthropic** gets `cache_control` on the instructions and on the request, so a conversation reads its earlier steps from the prompt cache. A step's thinking blocks go back unchanged with its tool results.
- **OpenAI** gets `store: false`, so OpenAI keeps no conversation, and gives back each step's reasoning items, which go back with its tool results. No tool is strict, since the server checks every argument against its JSON Schema.
- **A compatible endpoint** gets the instructions as the first system message.

A request that a `429`, a `5xx` or a lost connection fails before the model's first event goes again, twice at most, after its `Retry-After` or a growing wait. A `401` and the other refusals don't, and nothing goes again once an event has arrived. A stream that writes nothing for five minutes fails the step, since a model may think for minutes before it answers. The log gets the provider's own message, as the SDK words it, with `[redacted]` in place of a key that the provider echoed: the key of the settings that you passed, or one of the environment's. A `ProviderTarget` or a provider of your own hides its key from Halogen, which then redacts the environment's alone.

Over the SDK, a step has these rules of its own:

- The SDK reports a step's tokens when it ends. A step that ends before, because the user stopped the answer or the stream broke, counts a token for each byte that it sent and wrote against the user's daily budget, more than any tokenizer counts, so that stopping each answer spares nothing.
- An event of a stream is held to no size, since the SDK reads each event whole from the endpoint that you chose.
- An endpoint that sends a call's pieces without an index, as Gemini's does, or two calls under one index, gets its calls joined into one.

## See also

- How-to: [Add the in-panel assistant](assistant.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Reference: [Configuration](../reference/configuration.md)
- Test guide: [Test the assistant](../testing/assistant.md)
