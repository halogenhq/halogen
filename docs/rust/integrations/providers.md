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

The [in-panel assistant](assistant.md) answers through a provider: a model behind an API that your application chooses and pays for. Halogen speaks three wires itself, Anthropic's Messages API, OpenAI's Responses API and the Chat Completions that other endpoints share. Whichever answers, the tools, the approvals and the conversation run on your server.

## Name the provider in the environment

Set `AI_PROVIDER` and the provider's key in your application's environment:

```ini {title=".env"}
AI_PROVIDER=anthropic
ANTHROPIC_API_KEY=sk-ant-...
```

| `AI_PROVIDER` | Reads | Model unless set |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: set `OLLAMA_MODEL` |

These are the names that Laravel's AI SDK reads. `OLLAMA_URL` is `http://localhost:11434/v1` unless set.

Without `AI_PROVIDER`, the assistant is off, even where a key is set, so an application that holds a key for its own features never sends the panel's records by accident. A saved screen still opens while it is off.

A value that names none of the three, or a provider without its key or model, leaves the assistant off as well, and `halogen:doctor` names the problem:

```text
AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set.
```

[`Settings`](https://docs.rs/halogen/latest/halogen/assistant/struct.Settings.html) is the configuration section that holds these variables, which your code may read too.

## Choose the model

Each provider answers with its default model, which `ANTHROPIC_MODEL`, `OPENAI_MODEL` or `OLLAMA_MODEL` replaces. In code, `default_model` sets it on the provider, as the endpoint below does.

`ANTHROPIC_BASE_URL` and `OPENAI_BASE_URL` send the requests through a gateway that speaks the same API, such as your company's proxy. In code, `base_url` sets it.

## Use a compatible endpoint

Groq, Mistral, DeepSeek, Gemini, OpenRouter, vLLM and any other endpoint that speaks Chat Completions take [`OpenAiCompatible`](https://docs.rs/halogen/latest/halogen/assistant/struct.OpenAiCompatible.html), with the endpoint's URL, its key and the model. `provider` sets it in place of the environment's:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/compatible-endpoint]{meta='title="src/admin/assistant.rs"'}

Pass the assistant to the panel's `assistant`. A compatible endpoint without a default model fails a request that names none, before it sends anything.

## Choose a provider for each user

`provider_with` takes an async closure that gives the provider for the signed-in user, such as a store's own key or a model that keeps some data in the building. It runs for each message. A closure whose users get different kinds of provider boxes each in a `BoxTextProvider`:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/provider-for-each-user]{meta='title="src/admin/assistant.rs"'}

An error from the closure fails the message as a provider's failure does. `provider` and `provider_with` replace each other, and either replaces the environment's provider.

## Write a provider of your own

A provider is a type that implements [`TextProvider`](https://docs.rs/halogen/latest/halogen/assistant/trait.TextProvider.html). Its `stream_step` sends one step of the model, a `StepRequest`, and streams what the model writes:

| Event | Carries |
|---|---|
| `StepEvent::TextDelta` | A piece of the answer's text, a refusal's included |
| `StepEvent::ToolCall` | A tool call, once its arguments are whole |
| `StepEvent::Usage` | The tokens so far, each time the provider counts them |
| `StepEvent::Finish` | The step's text, calls, reason, tokens and the provider's own blocks, last |

This one answers every message with a notice while the store renews its contract with its provider:

::include[../../../rust/examples/shop/docs/integrations/src/providers.rs#integrations/providers/provider-of-your-own]{meta='title="src/admin/assistant.rs"'}

A provider keeps no state between steps: the assistant holds the conversation and runs the tools. It fails before its first event when the provider refuses the request, and an error in the stream ends the step. Its errors never show the key. A call's arguments that aren't JSON don't end the step: the call carries their text as a JSON string, and the model reads what was wrong with it.

A provider that answers in another's place while that one is busy asks `halogen::assistant::is_failoverable(&error)` of the error that the other returns before its first event. It reports a rate limit, credits or a quota run out, an overloaded or failing server and a lost connection.

## How the requests go

Each wire sends one streamed request for each step, through the framework's [HTTP client](https://laravel.com/rust/docs/0.x/http-client), whose fakes see it in tests.

- **Anthropic** sends `anthropic-version: 2026-10-21` and the key as a bearer token. The instructions and the request carry `cache_control`, so a conversation reads its earlier steps from the prompt cache. A step's thinking blocks go back unchanged with its tool results, and a step that sets no limit writes 64,000 tokens at most.
- **OpenAI** sends `store: false`, so OpenAI keeps no conversation. The instructions are the first developer message, and a step's reasoning items go back with its tool results. No tool is strict, since the server checks every argument against its JSON Schema.
- **A compatible endpoint** gets the instructions as the first system message, and asks for the tokens' count in the stream's last chunk. A call's pieces join by their `index`, and an endpoint that sends none, as Gemini does, sends each call whole.

A request that a `429`, a `5xx` or a lost connection fails before its first event goes again, twice at most, after its `Retry-After` or a growing wait. A `401` and the other refusals don't, and nothing goes again once an event has arrived. A stream that writes nothing for five minutes fails the step, since a model may think for minutes before it answers, and so does an event that isn't JSON or holds more than 1 MiB. The log gets the provider's own message, with `[redacted]` in place of the key.

A step that ends before the provider counted its tokens, because the user stopped the answer or the stream broke, counts a token for each byte that it sent and wrote against the user's daily budget.

## See also

- How-to: [Add the in-panel assistant](assistant.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Testing: [Test the assistant](../testing/assistant.md)
- Reference: [Configuration](../reference/configuration.md)
