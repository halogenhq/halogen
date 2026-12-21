---
title: Assistant protocol
description: The assistant's routes, its stream of sixteen chunks, a stored message as a UIMessage, and its limits, for a renderer or an interface of your own.
type: reference
related:
  - shared/routes
  - integrations/mcp-server
  - shared/pages
  - shared/keyboard-shortcuts
---

The panel's [assistant](../integrations/assistant.md) talks to the browser over a few JSON routes and one stream: the [AI SDK's UI message stream](https://ai-sdk.dev/docs/ai-sdk-ui/stream-protocol), version 1, as server-sent events. A renderer, or an interface of your own, draws a conversation from these alone. `contract/v1/assistant.schema.json` defines every body and chunk, and `@halogenhq/core` reads them.

The shared `panel.assistant` prop, an `AssistantPanel`, tells the page whether the user may open the assistant and where it answers:

| Key | Holds |
|---|---|
| `conversationsUrl` | `{panel}/assistant/conversations`, under the tenant's path in a panel with tenants |
| `screensUrl` | The page of the saved [screens](../integrations/screens.md), in a panel that keeps them |
| `canShareScreens` | Whether the user may share a screen with the team. Absent means no. |
| `description` | The line under an empty conversation's heading |
| `suggestions` | The questions that an empty conversation offers, six at most |
| `keyBindings` | The keys that open the assistant, apart by spaces, as `mod+j` |

The prop is absent for a user whom the assistant doesn't admit, when no provider serves it, while an admin acts as someone else, and outside a tenant in a panel with tenants. Every route below answers `404` then.

## Routes

Each route starts at `conversationsUrl`. Every route reads the user's own conversations in that panel and tenant, and another user's conversation answers `404`. Every route but a call's screen page only reads the session, so a stream that lasts holds no lock on it.

| Method | Path | Body | Answers |
|---|---|---|---|
| `GET` | `/` | | A `ConversationPage`: 20 conversations, the last used first. `?cursor=` takes the page's `nextCursor`. |
| `POST` | `/` | `ConversationMessageWrite` | The stream of the first answer. Its `start` chunk's metadata names the new conversation. |
| `GET` | `/{conversation}` | | `ConversationMessages`: the conversation and its messages, oldest first |
| `PATCH` | `/{conversation}` | `ConversationWrite` | The renamed `Conversation` |
| `DELETE` | `/{conversation}` | | `204`, the conversation and its messages deleted |
| `POST` | `/{conversation}/messages` | `ConversationMessageWrite` | The stream of the answer |
| `POST` | `/{conversation}/approvals` | `ApprovalsWrite` | The stream of the answer, going on with the approved calls |
| `GET` | `/{conversation}/run` | | The stream of the running answer, from its start, or `204` when none runs |
| `DELETE` | `/{conversation}/run` | | `204`, the running answer stopped. What it wrote stays. |
| `GET` | `/{conversation}/calls/{call}` | | A `ToolCallRecord`: the call's tool, its input and what the model read. An earlier answer's result reads as `emptied`, and its input stays. |
| `GET` | `/{conversation}/calls/{call}/screen` | | The page `Halogen/Screens/Show` of a call's screen, with its `source` |
| `GET` | `/{conversation}/calls/{call}/screen/{part}` | | The part's `ScreenPartData` |

A `Conversation` has its `id`, a ULID, its `title`, its `lastMessageAt` and, while its last answer runs or waits, that answer's `status`. A first message titles it with its words, cut at a word within 80 characters, until the user renames it.

A message carries the user's words in `text` and what they share in `context`. Each shared item is a reference: a record, a list with its query string, a selection as a bulk action sends it, a form, or a saved screen. The server reads each again as the user when the model asks for it, through `get-shared-context`. A form's `values` travel, since only the browser holds them, without its secrets and files. A screen goes by its ID, and the model can't read its parts.

A write waits for its user as a proposal, as [confirmation](../integrations/mcp-server.md#confirmation) describes. `ApprovalsWrite` answers every proposal that waits, once each, by its `id`, with `approved` and an optional `reason`, which the model reads and the contract holds to 1,000 characters. A body that leaves a proposal out or names one twice answers `422`, one that names a proposal that doesn't wait answers `404`, and an answer that waits for nothing answers `409`. A message sent while proposals wait declines them all.

## Stream

A stream answers `200` with `content-type: text/event-stream` and the header `x-vercel-ai-ui-message-stream: v1`. Each event is a `data:` line of one chunk's JSON, and the stream ends with `data: [DONE]`. The run goes on when the browser disconnects, and `GET {conversation}/run` reads it again from its start.

| Chunk | Holds |
|---|---|
| `start` | The message's `messageId` and `messageMetadata`, with its `conversationId`. A reader that follows a run gets it first too. |
| `start-step` | The start of a step, one call of the model |
| `text-start` | The start of a text, by `id` |
| `text-delta` | What comes next in the text `id`, as `delta` |
| `text-end` | The end of the text `id` |
| `tool-input-available` | A call: `toolCallId`, `toolName`, its `input`, `dynamic: true` and a `title` in the user's words |
| `tool-approval-request` | A call that waits for the user: its `approvalId` and its `approvalDescriptor`, a `Proposal` |
| `tool-approval-response` | The user's answer, `approved` or not, which a replay of the message holds too |
| `tool-output-available` | The end of a call, with what the user reads of it: a summary, a screen or suggestions |
| `tool-output-error` | A call that failed or was refused, with its `errorText` |
| `tool-output-denied` | A call that the user declined |
| `message-metadata` | A change of what the panel says of the answer, such as its status |
| `finish-step` | The end of a step |
| `data-wait` | A wait that the provider asked for before the run asks again, as on a rate limit or an overload, in `data.seconds`, rounded up. The protocol's transient data part, which no message keeps: the next chunk ends it. |
| `error` | A failure of the run, with its `errorText`. `finish` follows. |
| `abort` | The user's stop of the run, with its `reason` |
| `finish` | The end of the message, with its final `messageMetadata` |

A call's `toolCallId` is the panel's own, `call-{p}-{n}`: `p` is the answer's position in the conversation, and `n` the call's place among the answer's calls, from 0. It is unique in the conversation whatever ID the provider gave, and `{call}` in the routes above is that ID.

A `Proposal` is what the user approves, in the panel's own words. Its records and values are frozen on the server, so an approval runs what the proposal shows:

| Key | Holds |
|---|---|
| `label` | What it does, such as `Publish` |
| `records` | The records that it writes, up to ten, each a `title` and the `url` of a page that the user may open |
| `count` | How many records it writes, when there are more than `records` names |
| `changes` | Each field that a create or an update changes, from `old` to `new`. A `masked` change, a secret's, carries its new value and keeps the old one hidden. |
| `input` | The values that an action runs with, in its modal's order, each with its field's `label` and its `component` |
| `destructive` | Whether it can't be undone |
| `expiresAt` | When it lapses, in RFC 3339 |

What the model reads of a call stays on the server, and `GET {conversation}/calls/{call}` gives it. `tool-output-available` carries what the user reads: `ToolSummary` for the panel's tools, `ScreenOutput` for `show-screen` and `EditSuggestions` for `suggest-edits`. A `ToolSummary` has its `summary` line, up to ten `records`, and, for an action that ran, the `notification` whose actions offer its **Undo**. [The assistant's tools](../integrations/mcp-server.md#the-assistants-tools) gives what `show-screen`, `suggest-edits` and `get-shared-context` take and give.

## Stored message

A stored message is the AI SDK's `UIMessage`, as `GET {conversation}` gives it: an `id`, a `role`, its `parts` in order and its `metadata`. The parts are `text`, `step-start` and `dynamic-tool`. A `dynamic-tool` part's `state` follows its call: `input-available`, `approval-requested`, `approval-responded`, `output-available`, `output-error` or `output-denied`. Its `output`, `errorText` and `approval` follow that state.

`metadata` holds the `conversationId`, `createdAt` in RFC 3339, what the user `shared` as each chip named it, and an answer's `status`: `running`, `awaitingApproval`, `completed`, `stopped`, `failed` or `interrupted`. The user's own message has no status. A run that nothing wrote for 30 seconds reads as `interrupted`, as when its server ended.

## Limits

| Limit | Value | Past it |
|---|---|---|
| A message's text | 1 to 10,000 characters | `422` |
| What a message shares | 10 references | `422` |
| A renamed title | 1 to 255 characters | `422` |
| One run at a time in a conversation | | `409` for a second message or approval |
| Messages a minute, per user and panel | 10 unless the host sets another | `429` with `Retry-After` |
| Tokens a day, per user | 1,000,000 unless the host sets another | `429` with `Retry-After`, until the next day of the panel's time zone |
| Steps of one answer | 10 unless the host sets another | The answer ends with an `error` chunk, after what it wrote |
| Tool calls | 8 a step and 20 an answer | The calls past them have no part. The model reads `too_many_calls`, which tells it to call again in the next step, or to answer with what it read |
| A run's time | 5 minutes, from its start or from the approval that resumes it | The answer ends with an `error` chunk, after what it wrote |
| A proposal's life | 60 minutes | An approval after it runs nothing, and the call ends with `tool-output-error` |
| A conversation's life | 90 days after its last message unless the host sets another | `halogen:prune` deletes it |

A step sends the model the last 40 messages of the conversation. The answers before the last lose what their calls read, so the model reads a record again rather than trust an old copy.

## See also

- How-to: [Add the in-panel assistant](../integrations/assistant.md)
- Reference: [AI tools, results and confirmation](../integrations/mcp-server.md#ai-tools)
- Reference: [HTTP routes](routes.md)
- How-to: [Save and share the assistant's screens](../integrations/screens.md)
