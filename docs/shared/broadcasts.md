---
title: Broadcasts
description: Subscribe to panel changes, refresh authorized data and synchronize collaborative fields.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/routes
---

Use `panel.broadcasting` for the public `key`, `wsHost`, `wsPort`, `forceTls` and `authEndpoint`. POST to that endpoint for channel authorization.

## Channels

The table omits the transport's `private-` prefix. Trim surrounding slashes from the panel path, use `root` for an empty path and replace internal slashes with semicolons. Include the domain when configured. Append `.{tenant}` for tenant pages. Replace slashes in resource slugs too.

| Channel | Scope |
|---|---|
| `halogen.{panel}.{resource}` | List |
| `halogen.{panel}.{resource}.{key}` | Record and discussion |
| `halogen.{panel}.{page}` | Page discussion |
| `presence-halogen.{panel}.{resource}.{key}` | Members and focus |
| `halogen-navigation.{panel}` | Navigation badges |
| `halogen-user.{key}`, `halogen-user.{type}.{key}` | Notifications and queued runs |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | Collaborative draft |

The user's channel includes the type, as in `halogen-user.customer.1`, when the application's panels have several user types. Where two of the types share a name, a hash follows it.

For example, subscribe to `halogen.admin.orders` for the list under `/admin/orders`. Use `halogen.admin.orders.42` for the record with primary key 42, even when its route uses an order number.

A record with a dot or an invalid channel character in its primary key has no individual channel.

The server authorizes a channel when the browser joins it. Delivery continues until the connection closes, even if the user has since lost access. Events carry keys, and each reload applies the current policy.

## Events

[RecordsChanged](https://github.com/halogenhq/halogen/blob/main/contract/v1/broadcast.schema.json) names one to 100 primary keys. Reload affected props under the viewer's policy.

```json
{"panel":"/admin","tenant":null,"resource":"orders","keys":[42,43],"actor":1,"deleted":false}
```

The `actor` is the writer's key. Outside tenancy, `tenant` is explicitly null. Single writes publish at commit. Bulk writes, imports and reorders batch distinct keys. Long keys can shorten a batch. Deletions travel separately. Self-refreshing lists and badges throttle repeat reloads to once every two seconds.

| Event | Browser response |
|---|---|
| `DiscussionChanged` | Reload the discussion for the changed `message` ID. A post or edit separately returns `message` and `unnotified` mention IDs. |
| `halogen.navigation-badges` | On `{}`, reload all badges. |
| `halogen.notification`, `halogen.queued-run` | Show the notification or refresh progress for `id`. |
| `client-focus`, `client-awareness` | Mark the member's `path` until null, or apply caret `update`. Presence shares `id`, `name` and nullable `avatarUrl` without locking. |

[Application events](../panels/realtime.md#live-data) use private channels outside `halogen.` and `halogen-`. Substitute `{tenant}` and reload live props on receipt.

## Collaboration

GET `fields/{name}/collaboration` under the record for a base64 Yjs v1 `update`. Supply `state_vector` for a difference. Null means no draft.

POST `update` with `initial: true` only to seed from saved content. Resynchronize on `accepted: false`. Apply `halogen.collaboration` updates directly. A null broadcast update means the payload was too large. Fetch the difference.
