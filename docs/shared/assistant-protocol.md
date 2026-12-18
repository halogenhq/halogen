---
title: Assistant protocol
description: The assistant's routes, its stream of sixteen chunks, a stored message as a UIMessage, and its limits, for a renderer or an interface of your own.
type: reference
related:
  - shared/routes
  - shared/ai-tools
  - shared/pages
  - shared/keyboard-shortcuts
---

The panel's assistant talks to the browser over a few JSON routes and one stream: the [AI SDK's UI message stream](https://ai-sdk.dev/docs/ai-sdk-ui/stream-protocol), version 1, as server-sent events. A renderer, or an interface of your own, draws a conversation from these alone. `contract/v1/assistant.schema.json` defines every body and chunk, and `@halogenhq/core` reads them.

The panel's shared `panel.assistant` prop tells whether the user may open the assistant, and where it answers: `conversationsUrl`, and `screensUrl` when the panel keeps [screens](../rust/integrations/screens.md). Its absence means no assistant for this user, under impersonation and outside a tenant too.

## Routes

Each route starts at `conversationsUrl`, `{panel}/assistant/conversations`, under the tenant's path in a panel with tenants. Every route reads the user's own conversations in that panel and tenant. Another user's conversation answers `404`.

| Method | Path | Body | Answers |
|---|---|---|---|
| `GET` | `/` | | A `ConversationPage`: 20 conversations, the last used first. `?cursor=` takes the page's `nextCursor`. |
| `POST` | `/` | `ConversationMessageWrite` | The stream of the first answer. Its `start` chunk names the new conversation. |
| `GET` | `/{conversation}` | | `ConversationMessages`: the conversation and its messages, oldest first |
| `PATCH` | `/{conversation}` | `ConversationWrite` | The renamed `Conversation` |
| `DELETE` | `/{conversation}` | | `204`, the conversation and its messages deleted |
| `POST` | `/{conversation}/messages` | `ConversationMessageWrite` | The stream of the answer |
| `POST` | `/{conversation}/approvals` | `ApprovalsWrite` | The stream of the answer, going on with the approved calls |
| `GET` | `/{conversation}/run` | | The stream of the running answer, from its start, to a reader that follows it, or `204` when none runs |
| `DELETE` | `/{conversation}/run` | | `204`, the running answer stopped |
| `GET` | `/{conversation}/calls/{call}` | | A `ToolCallRecord`: the call's tool, input and result. An earlier answer's result reads as `emptied`, and its input stays. |
| `GET` | `/{conversation}/calls/{call}/screen` | | The page `Halogen/Screens/Show` of a call's screen, with its `source` |
| `GET` | `/{conversation}/calls/{call}/screen/{part}` | | The part's `ScreenPartData` |

A message carries the user's words in `text` and what they share in `context`: a record, a list as they filtered it, a selection, a form, or a screen. Each is a reference that the server reads again as the user when the model asks for it. A form's values travel, since only the browser holds them, and the server keeps the fields of the user's own form alone.

A write waits for its user as a proposal, as [confirmation](ai-tools.md#confirmation) describes. Answering approvals names each proposal that waits, with `approved` and an optional `reason` for a refusal. A message sent while proposals wait declines them.

## Stream

A stream answers `200` with `content-type: text/event-stream` and the header `x-vercel-ai-ui-message-stream: v1`. Each event is a `data:` line of one chunk's JSON, and the stream ends with `data: [DONE]`. The run goes on when the browser disconnects, and `GET {conversation}/run` reads it again from its start.

| Chunk | Holds |
|---|---|
| `start` | The message's `messageId` and `messageMetadata`, with its `conversationId`. A reader that follows a run gets it first too. |
| `start-step` | The start of a step, one call of the model |
| `text-start` | The start of a text, by `id` |
| `text-delta` | What comes next in the text `id`, as `delta` |
| `text-end` | The end of the text `id` |
| `tool-input-available` | A call: `toolCallId`, `toolName`, its `input`, and `dynamic: true` |
| `tool-approval-request` | A call that waits for the user, with its `approvalId` and what the user reads of it |
| `tool-approval-response` | The user's answer, `approved` or not, which a replay of the message holds too |
| `tool-output-available` | The end of a call, with what the user reads of it: a summary, a screen or suggestions |
| `tool-output-error` | A call that failed or was refused, with its `errorText` |
| `tool-output-denied` | A call that the user declined |
| `message-metadata` | A change of what the panel says of the answer, such as its status |
| `finish-step` | The end of a step |
| `data-wait` | A wait that the provider asked for before the run asks again, as on a rate limit or an overload, in `data.seconds`, rounded up. The protocol's transient data part, which no message keeps: the next chunk ends it. |
| `error` | A failure of the run, with its `errorText`. `finish` follows. |
| `abort` | The user's stop of the run |
| `finish` | The end of the message, with its final `messageMetadata` |

A call's `toolCallId` is the panel's own, `call-{p}-{n}`: `p` is the answer's position in the conversation, and `n` the call's place among the answer's calls, from 0. It is unique in the conversation whatever ID the provider gave, and `{call}` in the routes above is that ID. What the model reads of a call stays on the server. `tool-output-available` carries what the user reads: `ToolSummary` for the panel's tools, `ScreenOutput` for `show-screen` and `EditSuggestions` for `suggest-edits`. [The assistant's tools](ai-tools.md#the-assistants-tools) gives what `show-screen`, `suggest-edits` and `get-shared-context` take and give.

## Stored message

A stored message is the AI SDK's `UIMessage`, as `GET {conversation}` gives it: an `id`, a `role`, its `parts` in order and its `metadata`. The parts are `text`, `step-start` and `dynamic-tool`, whose `state` follows its call: `input-available`, `approval-requested`, `approval-responded`, `output-available`, `output-error` or `output-denied`.

`metadata` holds the `conversationId`, `createdAt` in RFC 3339, what the user `shared`, and an answer's `status`: `running`, `awaitingApproval`, `completed`, `stopped`, `failed` or `interrupted`. A run that stays silent for 30 seconds without finishing reads as `interrupted`.

## Limits

| Limit | Value | Past it |
|---|---|---|
| A message's text | 10,000 characters | `422` |
| What a message shares | 10 references | `422` |
| A renamed title | 255 characters | `422` |
| One run at a time in a conversation | | `409` for a second message or approval |
| Messages a minute, per user and panel | 10 unless the host sets another | `429` with when to send again |
| Tokens a day, per user and panel | 1,000,000 unless the host sets another | `429` until the next day of the panel's time zone |
| Steps of one answer | 10 unless the host sets another, 50 at most | The answer ends with what it wrote |
| Tool calls | 8 a step and 20 an answer | The calls past them have no part. The model reads `too_many_calls`, which tells it to call again in the next step, or to answer with what it read |
| A run's time | 5 minutes | The answer ends with an `error` chunk |
| A proposal's life | 60 minutes | An approval after it runs nothing, and the call reads "The proposal lapsed" |
| A conversation's life | 90 days after its last message unless the host sets another | `halogen:prune` deletes it |

A conversation shows its last 1,000 messages, and a step sends the model the last 40.

## See also

- Reference: [HTTP routes](routes.md)
- Reference: [AI tools, results and confirmation](ai-tools.md)
- How-to: [Add the in-panel assistant](../rust/integrations/assistant.md)
- How-to: [Save and share the assistant's screens](../rust/integrations/screens.md)
