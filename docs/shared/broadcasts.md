---
title: "Channels, events and broadcast payloads"
description: Private channel names, broadcast events, presence data and collaboration synchronization payloads.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/routes
  - realtime/live-data
---

A broadcast tells a browser which records changed, never what they hold. Each browser that shows one reloads it under its own user's policy, so a value never reaches someone who can't read it.

## Channels

The names below leave out the `private-` prefix that the transport adds to a private channel. The presence channel's name starts with `presence-`.

| Channel | What arrives on it |
|---|---|
| `halogen.{panel}.{resource}` | `RecordsChanged` for the resource's records |
| `halogen.{panel}.{resource}.{key}` | `RecordsChanged` for the record, and `DiscussionChanged` for its discussion |
| `halogen.{panel}.{page}` | `DiscussionChanged` for a page's discussion |
| `presence-halogen.{panel}.{resource}.{key}` | The users who have the record open, and the field each one is in |
| `halogen-navigation.{panel}` | `halogen.navigation-badges` for the navigation's badges |
| `halogen-user.{key}` | The user's notifications and the progress of their queued runs |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | The updates of a collaborative field's document |

`{panel}` is the panel's path without its slashes, or `root` for `/`. A panel with a domain puts the domain and `;` before it, and a tenant's page adds `.{tenant}` after it. `{resource}` is the resource's slug, with a cluster's `/` written `;`. `{key}` is a record's primary key, and a record whose key holds a dot has no channel of its own.

The shared `panel.broadcasting` object holds `key`, `wsHost`, `wsPort`, `forceTls` and `authEndpoint`. `key` is the Reverb application's public key, never its secret. `authEndpoint` is `{panel}/broadcasting/auth`, or `{panel}/{tenant}/broadcasting/auth` on a tenant's page. It authorizes each private channel under the panel's access, the tenant's membership and the record's policy. The navigation channel needs the panel's access and the tenant's membership alone.

## Events

| Event | Payload | What the browser does |
|---|---|---|
| `RecordsChanged` | `panel`, `tenant`, `resource`, `keys`, `actor`, `deleted` | Reloads the props that show those records, under the viewer's policy |
| `DiscussionChanged` | `message`, the message's ID | Reloads the discussion |
| `halogen.navigation-badges` | An empty object | Reloads the navigation's badges, which the server counts under the viewer's access |
| `halogen.notification` | A `Notification` | Shows the user's notification |
| `halogen.queued-run` | `id`, the run's batch | Reloads the run's progress |
| `halogen.collaboration` | `update`, a string or `null` | Applies the update, or fetches the state that it lacks |
| `client-focus` | `path`, a string or `null` | Marks the field that another user is in |
| `client-awareness` | `update` | Applies Yjs awareness data, such as another user's caret |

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

Each of the six `RecordsChanged` properties is required. `tenant` is `null` outside a panel with tenants, `keys` holds from one to 100 primary keys in the [record key representation](records.md#record-values-and-keys), and `actor` is the key of the user who wrote them.

A single write sends its event as it commits, with one key. A bulk action, an import's chunk and a reorder send theirs as the run ends: one event for up to 100 records, each record once. An event holds fewer records where long keys would take the request past the 10,000 bytes that Reverb accepts by default. Deleted records go in an event of their own. An event of several records goes to the resource's channel once and to the channel of each record that it names.

A list counts each changed key once. A list that refreshes itself reloads on the first event, then at most once every two seconds while more arrive.

### Navigation badges

A write of a resource that has a navigation badge also sends `halogen.navigation-badges` to the panel's navigation channel: once for a single write, and once for a whole run. Its payload is `{}`, since anyone whom the panel admits may follow the channel. Every badge of the sidebar reloads on that one channel, so a page needs one authorization however many badges it shows, and the badges reload at most once every two seconds.

### Your application's events [#application-events]

A list, a widget or the navigation's badges can also follow an event of your application's, on a private channel that it names outside `halogen.` and `halogen-`, with `{tenant}` standing for the tenant's segment. The event arrives under your application's name for it, with a payload that the contract doesn't describe. The renderer only reloads the page's live props on it, and a list counts each such event as one change, since it names no record. [Live data](../rust/realtime/live-data.md#follow-your-own-event) declares one.

## Presence

A `PresenceMember` holds `id`, `name` and `avatarUrl`, which is `null` for a user without an avatar. It leaves out the user's email address. A `client-focus` whisper holds `path`, a field's path such as `title`, or `null` once the user leaves the field. It never holds the field's value.

Presence locks nothing. The record's version still protects each save, and a renderer handles a record that another user deletes while it's open.

## Collaboration synchronization

`GET {record}/fields/{name}/collaboration` answers the draft of a collaborative field's document as `{"update": …}`, in Yjs's first encoding and base64. With `?state_vector=`, a base64 state vector, it answers what the draft holds beyond that state, and without one the whole draft. `{"update":null}` means that the document has no draft yet.

`POST {record}/fields/{name}/collaboration` sends `update`, and `initial: true` for the document's first content, taken from the field's saved value. It answers `{"accepted":true}` or `{"accepted":false}`. An initial update for a document that has a draft, or an update for a draft that's gone, isn't accepted, and the browser synchronizes again.

The others' browsers receive the update as `halogen.collaboration`. Its `update` is `null` when the update was too large to broadcast, and each browser then fetches what it lacks with its own state vector. `update` is always present: `null` is a signal of the protocol, not an absent value.

## Discussions

A post or an edit answers with `message`, the message as its author sees it, and `unnotified`. `unnotified` lists the mentioned users who got no notification because they don't exist or can't read the discussion, by the IDs that the request sent. The broadcast carries the changed message's ID alone. Fetch the message through the discussion's authorized endpoint before showing it.

## See also

- How-to: [Keep lists, records and widgets live](../rust/realtime/live-data.md)
- Explanation: [Declarations, the schema and the renderer](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Test frontend contracts and accessibility](frontend-conformance.md)
