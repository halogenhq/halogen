---
title: Set up broadcasting
description: Connect a panel to Reverb, run its broadcast queue, and authorize the private channels that keep open pages current.
type: how-to
related:
  - realtime/live-data
  - realtime/presence
  - deployment/realtime
  - testing/events-and-notifications
prerequisites:
  - realtime
---

Connect open Shop pages to Reverb so a save refreshes the other browsers that show its record. Read [Realtime and collaboration](index.md) first, and give the application a queue connection for its broadcasts.

## Turn broadcasting on

Call `Broadcasting` on every panel that needs it:

::include[../../../go/examples/shop/docs/realtime/set-up/admin/panel.go#realtime/set-up/1]{meta='title="admin/panel.go"'}

Once a write of the panel commits, the panel broadcasts a `halogen.RecordsChanged` that names its panel, tenant, resource, writer, the primary keys and whether the records were deleted. A bulk action, an import or a reorder sends one event for up to 100 records. Each recipient reloads them through its own access rules.

A write of a resource that has a navigation badge also sends `halogen.navigation-badges` to the panel's navigation channel, once for a whole run. The event carries nothing. Every badge in the sidebar follows that one channel, so a page asks for one authorization however many badges it shows, and each browser counts its badges again under its own user's access. A change made outside the panel reaches its pages through an [event of your own](live-data.md#follow-your-own-event) or polling.

## Connect to Reverb

Laravel for Go publishes to Reverb with no package of yours. Configure the application's credentials and connection:

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Start the local server beside the application:

```shell
laravel reverb:start
```

The panel reads the default broadcast connection when it registers. The browser receives the key and the address, and the secret stays on the server. The panel adds the connection's origin to its [Content Security Policy](../deployment/csp.md)'s `connect-src`. [Laravel for Go's broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#configuration) covers the connection's configuration.

A `log` or `discard` connection, or a Reverb connection without a key, gives the browser no socket. The lists of a panel that broadcasts then poll every 15 seconds, and forms and badges load with their page. A configured socket that loses its connection doesn't start polling.

## Run a queue worker

A record's broadcast waits on the queue, so run a [queue worker](https://laravel.com/go/docs/0.x/queues#running-the-worker) as well as Reverb. A broadcast that can't be queued is reported, and a job that can't reach Reverb fails in the worker. Neither undoes the committed write. [Run realtime in production](../deployment/realtime.md) covers the processes a deploy runs.

## Know the channels

| Channel | Required access |
|---|---|
| `halogen.{panel}.{resource}` | The resource policy's `ViewAny` |
| `halogen.{panel}.{resource}.{key}` | The record's `View`, or else its `Update`, within the user's scope |
| `presence-halogen.{panel}.{resource}.{key}` | The record channel's access |
| `halogen-navigation.{panel}` | The panel's admission |
| `halogen-user.{key}` | The matching user |
| A channel that a list follows (`LiveOnChannel`) | The `ViewAny` of a resource whose list follows it |

The table leaves out the transport's `private-` prefix. The panel authorizes the channels at `POST {path}/broadcasting/auth`, behind its own middleware. Record channels use primary keys, even when the pages' URLs use another route key, and a key that holds a dot or a character a channel's name can't hold has no record channel.

`{panel}` is the panel's path without its outer slashes, with each inner slash written `;`, and `root` for a panel at `/`. `{resource}` writes the `/` of a resource's path as `;` too. A cluster's resource is `store;settings`, and a nested resource joins its parent's slug, the parent record's route key and its own slug, as `orders;1042;items`, whose channels the panel authorizes to a user who may view that order. [Broadcasts](../../shared/broadcasts.md) defines the wire names and data.

Anyone whom the panel admits may follow the navigation channel. A staff member who can't list orders therefore learns that some resource with a badge changed at that moment, though never which resource, which record or who wrote it. Each such write makes every open page of the panel reload its badges, at most once every two seconds, and only the counts that the user may see come back.

## Broadcast under tenants

A tenant's channels hold the tenant's URL segment after the panel's, as `halogen.admin.acme.orders` and `halogen-navigation.admin.acme`. The panel authorizes them at `POST {path}/{tenant}/broadcasting/auth`, once it has checked that the user belongs to the tenant, and refuses another tenant's channels there. The endpoint outside the tenant authorizes the user's notification channel alone.

## Send a notification to open tabs

Broadcast a notification to its recipient:

::include[../../../go/examples/shop/docs/realtime/set-up/admin/mark_as_shipped.go#realtime/set-up/5]{meta='title="admin/mark_as_shipped.go"'}

A closed tab misses live delivery, so store a database notification too when the message must wait for the user. [Broadcast a notification](../notifications/broadcast.md) covers sending both.

## Troubleshooting

A missing refresh pill can mean an idle queue, a missing key or a Reverb server that isn't running. A `403` from the channel's authorization means the resource, record, panel or tenant check refused the user. When the browser can't connect, check the proxy's routing and any `connect-src` that a proxy or CDN adds.

## See also

- How-to: [Keep lists, records and widgets live](live-data.md)
- How-to: [Run realtime in production](../deployment/realtime.md)
- Reference: [Broadcast wire data](../../shared/broadcasts.md)
- How-to: [Broadcast a notification](../notifications/broadcast.md)
