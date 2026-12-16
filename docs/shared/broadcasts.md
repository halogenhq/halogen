---
title: "Channels, events and broadcast payloads"
description: Private channel names, broadcast events, presence data and collaboration synchronization payloads.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/routes
---

Broadcasts tell a browser which data changed. The browser reloads authorized props instead of trusting another user's record values.

## Channels

Channel names below omit the `private-` prefix used by the transport. Presence names include `presence-`.

| Channel | Purpose |
|---|---|
| `halogen.{panel}.{resource}` | Resource writes |
| `halogen.{panel}.{resource}.{key}` | Record writes and discussion changes |
| `presence-halogen.{panel}.{resource}.{key}` | People viewing a record and their focused fields |
| `halogen-user.{key}` | A user's notifications and queued-run progress |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | A collaborative field's updates |

The panel token is its path without slashes, or `root` for `/`. A domain precedes it with `;`. A tenant adds `.{tenant}` to the panel portion. A clustered resource replaces its slash with `;`. Record keys here are primary keys; a key containing a dot gets no record channel.

The shared `panel.broadcasting` object contains `key`, `wsHost`, `wsPort`, `forceTls` and `authEndpoint`. It contains the public application key, never the secret. Channel authorization runs through the panel's authenticated endpoint and its tenant and record rules.

## Events

| Event | Payload | Browser behavior |
|---|---|---|
| `RecordsChanged` | `panel`, nullable `tenant`, `resource`, `keys`, `actor`, `deleted` | Reload relevant props under the viewer's policy |
| `DiscussionChanged` | `message` ID | Reload discussion data |
| `halogen.notification` | `Notification` | Show the user's notification |
| `halogen.queued-run` | `id` batch | Reload progress |
| `halogen.collaboration` | Nullable `update` | Apply the update or fetch missing state |
| `client-focus` | Nullable `path` | Mark the field another user focuses |
| `client-awareness` | `update` | Apply Yjs awareness data |

```json
{
  "panel": "/admin",
  "tenant": null,
  "resource": "orders",
  "keys": [10263, 10264],
  "actor": 1,
  "deleted": false
}
```

All six `RecordsChanged` properties are required. The event carries identity and deletion state, not the record projection. Keys use the [safe record-key representation](records.md#record-values-and-keys).

A single write sends its event as it commits, with one key. A bulk action, an import and a reorder send theirs as the run ends, or a queued run's job: one event for up to 100 records, and fewer where long keys would take it past the 10,000 bytes that Reverb accepts by default. Deleted records go in an event of their own. An event of several records goes to the resource's channel once and to the channel of each record that it names.

A list counts each key once. A list that refreshes itself reloads on the first event, then at most once every two seconds while more arrive.

## Presence

A `PresenceMember` has required `id`, `name` and nullable `avatarUrl`. It omits the user's email. A focus whisper contains `path`, set to a field path or `null` after leaving it; it never carries field values.

Presence doesn't lock a record. Version checks still protect writes. A renderer must handle another user deleting the record while it is open.

## Collaboration synchronization

A collaboration GET answers `{"update":null}` if no draft exists. With `state_vector`, the response contains the Yjs update beyond that base64 state vector; without it, the response contains the whole draft.

A POST sends `update` and optional boolean `initial`. Updates use Yjs's first encoding in base64. The response is `{"accepted":true}` or `{"accepted":false}`. A rejected initial update or a vanished draft makes the browser synchronize again.

A broadcast's `update: null` means the update was too large to broadcast. Fetch the missing state using the local state vector. Omitting `update` is invalid: null is a required protocol signal, not absence.

## Discussions

A posted or edited discussion response contains `message` and `unnotified`, the IDs that weren't notified because they don't exist or can't read the discussion. The broadcast carries only the changed message ID. Fetch the message through the authorized discussion endpoint before displaying its content.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
