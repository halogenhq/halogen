---
title: Assistant Protocol
description: Stream an answer, replay a disconnected run and submit decisions for pending proposals.
type: reference
related:
  - shared/pages
  - shared/routes
---

Start at `panel.assistant.conversationsUrl`. Hide the assistant when `panel.assistant` is absent. Use optional `description`, up to six `suggestions` and `keyBindings` for the empty state and shortcuts. `screensUrl` opens saved screens. Sharing requires `canShareScreens`.

The collection lives at `assistant/conversations` under the panel or tenant. Access requires a provider and an admitted user outside impersonation. A conversation outside that user's scope returns `404`.

## Routes

| Method and relative path | Result |
|---|---|
| GET collection | Up to 20 conversations, most recently used first. Pass `nextCursor` as `cursor`. |
| POST collection | Stream the first answer. Read `conversationId` from start metadata. |
| GET `/{id}` | Conversation and messages in chronological order |
| PATCH or DELETE `/{id}` | Rename with `title` (1 to 255 characters) or delete with `204` |
| POST `/{id}/messages` | Stream another answer |
| POST `/{id}/approvals` | Resume with decisions |
| GET or DELETE `/{id}/run` | Replay from the start or stop. An idle GET returns `204`. Stopping retains partial output. |
| GET `/{id}/calls/{call}` | Tool, input and result. Earlier results can be `emptied`. |
| GET `/{id}/calls/{call}/screen` | Open the screen. Append `/{part}` for one part's data. |

Send `text` (1 to 10,000 characters) with up to ten `context` references to records, lists, selections, forms or screens. Omit secrets and files from form values. List and selection queries omit `?` and allow 8,192 characters.

```json
{"text":"Which orders need attention?"}
```

## Stream

Read `text/event-stream` with `x-vercel-ai-ui-message-stream: v1`. Parse each `data:` payload as a [chunk](https://github.com/halogenhq/halogen/blob/main/contract/v1/assistant.schema.json) until `[DONE]`. Disconnecting leaves the run active. Replace the message on replay to avoid duplicate text.

| Chunks | Handling |
|---|---|
| `start`, `message-metadata` | Initialize by `messageId` and update `messageMetadata`. |
| `start-step`, `finish-step` | Delimit each model call. |
| `text-start`, `text-delta`, `text-end` | Append `delta` by text `id`. |
| `tool-input-available`, `tool-approval-request`, `tool-approval-response` | Attach the proposal by `toolCallId`. Match the decision by `approvalId`. |
| `tool-output-available`, `tool-output-error`, `tool-output-denied` | Display summary, screen or suggestions, report `errorText` or mark refusal. |
| `data-wait` | Show `data.seconds` until the next chunk. |
| `error`, `abort`, `finish` | Report failure, stop reason or final metadata. |

## Approvals

Show the `approvalDescriptor` label, summary, up to ten records and `expiresAt`. Include `count`, `changes`, `input`, `destructive` and `undoable` when supplied. Answer each pending `approvalId` once.

```json
{"answers":[{"id":"01JAZ6K7VAX8R59JAE5D23BVTB","approved":false,"reason":"Keep this order open."}]}
```

Reasons allow 1,000 characters. Missing or duplicate answers return `422`, unknown IDs `404`, concurrent runs or nothing pending `409`. Sending another message declines outstanding proposals.

## Stored messages and limits

Keep `id`, `role`, ordered `parts` (`text`, `step-start`, `dynamic-tool`) and `metadata` with `conversationId`, `createdAt` and shared labels. Answer statuses are `running`, `awaitingApproval`, `completed`, `stopped`, `failed` and `interrupted`. Thirty seconds without a heartbeat signals interruption. Each step reads the last 40 messages.

Defaults allow ten messages per minute and one million tokens daily. Respect `Retry-After` on `429`. The default step limit is ten. Allow eight calls per step and twenty per answer. Runs time out after five minutes. Proposals expire after an hour. Default retention is 90 days.
