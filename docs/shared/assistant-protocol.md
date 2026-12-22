---
title: Assistant Protocol
description: Send a message to the assistant, read its answer as it arrives, and let the user approve what it wants to change.
type: reference
related:
  - shared/routes
  - shared/page-props
  - ai-and-api/assistant
  - ai-and-api/assistant-screens
---

## Introduction

The [assistant](../ai-and-api/assistant.md) answers questions in the panel and proposes changes. This page describes the requests behind it. You need it if you draw the assistant yourself, or connect another client to it.

In JavaScript, `createConversation` from `@halogenhq/core/assistant` does everything on this page. You only have to draw the messages.

## Starting

`panel.assistant` says where the conversations are and what to show first. It is missing when the panel has no assistant or this user may not use it, so hide the button.

| Key | Holds |
|---|---|
| `conversationsUrl` | Where the conversations are, such as `/admin/assistant/conversations`. |
| `description` | A text for the first screen. |
| `suggestions` | Up to four questions to start with. |
| `keyBindings` | The shortcuts, separated by spaces. The default is `mod+j`. |
| `screensUrl` | Where the saved [screens](../ai-and-api/assistant-screens.md) are. |
| `canShareScreens` | Whether the user may share a screen with others. |

A user only reaches their own conversations, in this panel and this tenant. Anything else answers `404`. An admin who is using the panel as another user has no assistant.

## Conversations

These paths start at `conversationsUrl`:

| Request | Does |
|---|---|
| `GET` | Lists up to 20 conversations, with the last used first. For more, pass `nextCursor` as `cursor`. |
| `POST` | Starts a conversation with a message, and streams the answer. |
| `GET /{id}` | Returns the conversation with its messages, oldest first. |
| `PATCH /{id}` | Changes the `title`, which has 1 to 255 characters. |
| `DELETE /{id}` | Deletes it, and answers `204`. |
| `POST /{id}/messages` | Sends another message, and streams the answer. |
| `POST /{id}/approvals` | Sends what the user [decided](#approvals), and streams the rest. |
| `GET /{id}/run` | [Reads a running answer](#reading-an-answer-again) from its start. |
| `DELETE /{id}/run` | Stops the answer. What is already written stays. |
| `GET /{id}/calls/{call}` | Returns the tool of a step, what the model sent it and what it read. |
| `GET /{id}/calls/{call}/screen` | Shows a screen that the assistant built. Add `/{part}` for the data of one part. |

A conversation has an `id`, a `title` and `lastMessageAt`. It has a `status` while an answer is running or waits for the user.

## Sending a message

A message is a text of up to 10,000 characters:

```json
{ "text": "Which orders need attention?" }
```

You may add what the user is looking at, as up to ten items in `context`. Send where it is and not what it says, because the server reads it again for this user:

| `type` | Also needs |
|---|---|
| `record` | The `resource` and the `key`. |
| `list` | The `resource` and the `query` of the list, without the question mark. |
| `selection` | The `resource`, and the `selection` as a [bulk action](routes.md#actions) sends it. If it holds every row, add the `query`. |
| `form` | The `resource` and the `values`, with the `key` of a saved record. |
| `screen` | The `id` of a saved screen. |

A record of a nested resource also needs the key of its `parent`. A `query` may have 8,192 characters. Leave passwords and files out of the `values`, as `sharedFormValues` does.

Sending a message declines every proposal that is still open.

## Reading the answer

The answer is a stream of server-sent events. It follows version 1 of the message stream of the [AI SDK](https://ai-sdk.dev/docs/ai-sdk-ui/stream-protocol), and has the header `x-vercel-ai-ui-message-stream: v1`. Each event holds one JSON object, and the last one is `[DONE]`:

```text
data: {"type":"text-delta","id":"text-1","delta":"Three orders "}

data: {"type":"text-delta","id":"text-1","delta":"are waiting."}

data: [DONE]
```

The `type` says what to do with it:

| Type | What to do |
|---|---|
| `start` | Begin the answer. It has a `messageId`, and `messageMetadata` with the ID of the conversation. |
| `message-metadata` | Replace the metadata. |
| `start-step`, `finish-step` | Mark one call of the model. An answer may need several. |
| `text-start`, `text-delta`, `text-end` | Add `delta` to the text with this `id`. |
| `tool-input-available` | Show that the assistant uses a tool. The `toolCallId` names this use. |
| `tool-approval-request` | Ask the user to [approve](#approvals) it. |
| `tool-approval-response` | Show what the user decided. |
| `tool-output-available` | Show the result. |
| `tool-output-error` | Show the `errorText`. |
| `tool-output-denied` | Show that the user declined. |
| `data-wait` | Show that the answer goes on in `data.seconds`, for example when the provider is busy. |
| `error` | Show the `errorText`. |
| `abort` | The user stopped the answer. |
| `finish` | The answer is complete. It has the final metadata. |

A result comes in three kinds. A summary has a text and may name records. A screen has a `screen` to open. Suggestions have a value for each field of the form that the user shared, and the user decides which ones to accept.

### Reading an answer again [#reading-an-answer-again]

The answer goes on when the connection is lost or the user closes the page. When they return, call `GET /{id}/run`. It sends every event from the beginning, so replace the unfinished message and don't add to it. If nothing is running, the answer is `204`.

## Approving changes [#approvals]

The assistant can't change a record without the user. It sends a proposal in `approvalDescriptor`, and the answer stops until the user decides. The proposal has:

| Key | Holds |
|---|---|
| `label`, `summary` | What the assistant wants to do, in words. |
| `records` | Up to ten of the records, by their title. |
| `count` | How many there are, if there are more. |
| `changes` | The old and the new value of each field, for a save. |
| `input` | The values that an action runs with. |
| `destructive` | Whether it deletes something. Make the button say so. |
| `undoable` | Whether the user can undo it afterwards. |
| `expiresAt` | When the proposal lapses. |

The server keeps the records and values of a proposal, so they can't change after the user has seen them.

Send one answer for each proposal, with its `approvalId`. The user may give a reason of up to 1,000 characters, and the assistant reads it:

```json
{
  "answers": [
    { "id": "01JAZ6K7VAX8R59JAE5D23BVTB", "approved": false, "reason": "Keep this order open." }
  ]
}
```

The server refuses some answers:

| Status | Reason |
|---|---|
| `422` | A proposal has no answer, or has two. |
| `404` | The ID is unknown. |
| `409` | Nothing waits for an answer, or the conversation is already running. |

## Stored messages

`GET /{id}` returns the messages as they are kept. Each one has an `id`, a `role`, its `parts` in order and its `metadata`. A part is a `text`, a `step-start` or a `dynamic-tool`.

The metadata has the `conversationId`, `createdAt`, and what the user `shared`. An answer also has a `status`:

| Status | Meaning |
|---|---|
| `running` | The model is working on it. |
| `awaitingApproval` | It waits for the user. |
| `completed` | It is done. |
| `stopped` | The user stopped it. |
| `failed` | The provider or the application failed. |
| `interrupted` | Nothing was written for 30 seconds, for example because a server stopped. |

`GET /{id}/calls/{call}` shows what the model read in one step. If the result is an object whose `error` is `emptied`, it belonged to an earlier answer. The server removes old results, so the model doesn't read them again with every message.

## Limits

These limits always apply:

| Limit | Value |
|---|---|
| Messages of the conversation that the model reads | The last 40 |
| Tools in one step, and in one answer | 8 and 20 |
| Time for one answer | 5 minutes |
| Time to decide on a proposal | 1 hour |

An application may [change these](../ai-and-api/assistant.md#limiting-use-and-cost):

| Limit | Default |
|---|---|
| Messages of a user | 10 per minute |
| Tokens of a user | 1,000,000 per day |
| Steps in one answer | 10 |
| Time that a conversation is kept | 90 days after its last message |

A user who reaches a limit receives a `429`. `Retry-After` says how many seconds to wait.
