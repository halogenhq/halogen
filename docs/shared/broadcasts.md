---
title: Broadcasts
description: Listen to the changes that others make, reload what they affect, and edit a text together.
---

## Introduction

A panel may tell open pages that something changed. A page then loads the affected props again, and the user sees the change without reloading. [Realtime](../panels/realtime.md) shows how to turn this on.

An event doesn't hold the values of a record. It only says which records changed. The page asks the server for them, and the server checks what this user may see.

In a renderer, you rarely handle an event yourself. Core opens the connection, and Inertia reloads the props that belong to an event.

## Connecting

Events travel over a socket that speaks the Pusher protocol. `panel.broadcasting` holds what you need, and it is missing if the panel doesn't broadcast:

```json
{
  "key": "shop-key",
  "wsHost": "ws.example.com",
  "wsPort": 443,
  "forceTls": true,
  "authEndpoint": "/admin/broadcasting/auth"
}
```

In a renderer, create the client once for the document. The first call of `connect` opens the connection:

```ts
import { createRealtime } from '@halogenhq/core/realtime'

const realtime = createRealtime({ notify: showToast })

if (panel.broadcasting) await realtime.connect(panel.broadcasting)
```

`connect` returns the Pusher client, and asks for access to each channel. `notify` receives the notifications for the user.

### When the socket is lost

Core watches the connection that `connect` opens. `isSocketLost()` says whether the socket is lost, and `subscribeToSocket` calls you when that changes. Poll the props that the socket would reload for as long as it is lost:

```ts
import { isSocketLost, subscribeToSocket } from '@halogenhq/core'

const unsubscribe = subscribeToSocket(() => (isSocketLost() ? poll.start() : poll.stop()))
```

After a working connection, each tab hears of a loss and of a return at a random moment within 15 seconds, so that the tabs don't all ask at once. Inertia then reloads each live prop once.

### Using another client

If you use another client, ask for access yourself. Send a `POST` request to `authEndpoint` before you listen to a channel:

```json
{ "socket_id": "1234.5678", "channel_name": "private-halogen.admin.orders" }
```

`socket_id` is the ID that the socket server gave your connection. Pass the answer on to the socket server. A channel that the user may not hear is refused.

## Channels

All channels are private or presence channels. The protocol adds `private-` to the name of a private one, which the table leaves out:

| Channel | Carries |
|---|---|
| `halogen.{panel}.{resource}` | Changes to the records of a list. |
| `halogen.{panel}.{resource}.{key}` | Changes to one record, and to its discussion. |
| `halogen.{panel}.{page}` | Changes to the discussion of a page. |
| `presence-halogen.{panel}.{resource}.{key}` | Who has the record open, and which field they are in. |
| `halogen-navigation.{panel}` | Changes to the counts in the menu. |
| `halogen-user.{key}`, `halogen-user.{type}.{key}` | Notifications and queued actions of one user. |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | A text that several people edit. |

For a panel at `/admin`, the list of orders listens to `halogen.admin.orders`. The order with the ID 42 has `halogen.admin.orders.42`. This is its primary key, even if the URL shows its number.

If the panels of your application have several types of user, the user's channel names the type, as in `halogen-user.customer.1`. If two types have the same name, a hash follows it.

The server checks access when the browser joins a channel. Events then arrive until the connection closes, even if the user loses access in the meantime. They only hold keys, and the server checks access again on each reload.

### Building a name

A few characters can't be in a channel's name, so the parts change a little:

- `{panel}` is the path without the slashes around it. A panel at `/` is `root`.
- If the panel has a domain, the domain comes first, followed by a semicolon.
- Under a tenant, `{panel}` ends with a dot and the tenant.
- A slash inside a path or a slug becomes a semicolon.

A record whose primary key has a dot, or another character that a channel can't have, has no channel of its own. Its list still hears about it.

### Your application's own events

An application may let a page follow [an event of its own](../panels/realtime.md#live-data). It uses a private channel whose name doesn't start with `halogen.` or `halogen-`. If the name has `{tenant}`, put the tenant in its place. When the event arrives, reload the props that the page connects to it.

## Events

Each event has a name and a small payload:

| Event | Payload | What to do |
|---|---|---|
| `RecordsChanged` | Which records changed | Reload the list or the record. |
| `DiscussionChanged` | The ID of a `message` | Reload the discussion. It is also sent when an answer of the assistant starts, ends, fails or is stopped. |
| `halogen.notification` | A notification | Show it as a toast. |
| `halogen.queued-run` | The `id` of a queued action | Reload its progress. |
| `halogen.navigation-badges` | An empty object | Reload the counts in the menu. |
| `halogen.collaboration` | An object with an `update`, which may be `null` | Apply it to the [text](#collaboration). |

When a user posts or edits a message, the answer of the request holds the `message`. It also holds `unnotified`, the IDs of the mentions that received no notification. These users may not read the discussion, or don't exist.

### Changed records

This event says that Olivia changed two orders:

```json
{
  "panel": "/admin",
  "tenant": null,
  "resource": "orders",
  "keys": [42, 43],
  "actor": 1,
  "deleted": false
}
```

- `keys` holds between one and 100 primary keys, each of them once.
- `actor` is the key of the user who made the change.
- `tenant` is `null` in a panel without tenants.
- `deleted` is `true` when the records are gone. Deleted records never share an event with changed ones.

The server sends the event when the change is saved for good. An import, a bulk action and a change of the order send their records in groups, so a large one doesn't send an event for each row. If the keys are long, a group may hold fewer than 100.

A list that reloads by itself does so at most once every two seconds. So do the counts in the menu.

### Who has a record open

The presence channel says who else has the record open. Each member has an `id`, a `name` and an `avatarUrl`, which may be `null`.

Browsers also send events to each other, without the server:

| Event | Channel | Payload |
|---|---|---|
| `client-focus` | The presence channel | The `path` of the field that the user is in, or `null` when they leave it. |
| `client-awareness` | The channel of a shared text | An `update` with the position of their cursor. |

They show who works where. They don't lock a field, so two people may still change the same one.

## Editing a text together [#collaboration]

A rich text may accept [several authors at once](../panels/collaboration.md). Their changes are [Yjs](https://yjs.dev) updates, which merge in any order. The server keeps the draft until someone saves the record.

### Using the provider of core

`@halogenhq/core/collaboration` connects a Yjs document to the server and to the other browsers:

```ts
import {
    collaborationChannel,
    collaborationUrl,
    CollaborationProvider,
    httpTransport,
} from '@halogenhq/core/collaboration'
import * as Y from 'yjs'

const doc = new Y.Doc()
const url = collaborationUrl('/admin/orders/10320', 'notes')
const provider = new CollaborationProvider(doc, httpTransport(url), {
    seed: (fragment) => writeSavedText(fragment),
})

await provider.ready

if (!provider.refused) {
    const client = await realtime.connect(panel.broadcasting)
    const name = collaborationChannel('halogen.admin.orders.42', 'notes')
    provider.connect(client.subscribe(`private-${name}`))
}
```

- `seed` writes the saved text into the document when there is no draft. You write this function.
- `ready` resolves when the document has its content. `seeded` then says whether it came from the saved text.
- `refused` is `true` when the server doesn't let the user join. They then edit the text alone.
- `connect` sends and receives changes on the channel. `awareness` holds the cursors of the others.
- `withoutCarets()` stops sending the cursor. Call it if your socket server refuses events between browsers.
- `destroy()` ends the work. Call it when the editor goes away, and leave the channel.

### Writing your own provider

Updates are in version 1 of the encoding of Yjs, and written in base64. The same is true for the state of a document. Follow these steps:

1. Send `GET {record}/fields/{name}/collaboration`. The answer has the draft in `update`, or `null` if there is none.
2. If there is no draft, start one from the saved text. Send your first update with a `POST` to the same path, with `initial: true`.
3. Send every later change as an `update`, with `initial: false`. The answer says whether the draft `accepted` it.
4. Apply the updates that arrive as `halogen.collaboration` events.

If `accepted` is `false`, someone else started the draft first, or the draft is gone. Read it again from the server.

An update may be too large for an event, which is then `{"update":null}`. Ask for what you are missing. Send the state vector of your own document as `state_vector` in the query, and the server answers with the difference.
