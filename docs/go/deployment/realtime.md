---
title: Run realtime in production
description: Configure Reverb delivery, channel authorization and polling fallback.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Connect a broadcasting panel to a production Reverb service. Complete [Set up broadcasting](../realtime/set-up.md), then check that both the browsers and the application reach the server.

## Enable broadcasting on the panel

`Broadcasting` gives the pages their live props and their channels. Delivering the broadcasts also needs the application's broadcast connection and a queue worker.

::include[../../../go/examples/shop/docs/realtime/set-up/admin/panel.go#deployment/realtime/1]{meta='title="admin/panel.go"'}

## Use a managed Reverb server

Set the Reverb credentials and the server's public host, port and scheme. The secret signs the application's publications and stays out of the page's props; the browsers receive the key and the address. `https` selects secure WebSockets. Both the application's and the browsers' networks must reach the address.

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
REVERB_HOST=ws.shop.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

`laravel reverb:start` serves local development alone. [Laravel for Go's WebSockets guide](https://laravel.com/go/docs/0.x/websockets#production) points production at Laravel Cloud's managed Reverb.

## Run a worker for the broadcasts

A write's broadcast goes out once its transaction commits, and reaches the browsers when a worker delivers it. A Reverb server that is briefly unreachable makes the job retry. If other jobs delay the updates, give the broadcasts a queue or a connection of their own with `BROADCAST_QUEUE` or `BROADCAST_QUEUE_CONNECTION`, as [Laravel for Go's broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#delivery-and-transactions) describes.

## Let the browsers connect

Forward the channels' authorization requests to the application, let the panel's host open connections on Reverb, and inspect every Content Security Policy that a proxy or CDN adds. Each enforced policy must allow the WebSocket origin.

| Part | Requirement |
|---|---|
| CSP | The panel adds the Reverb origin to `connect-src`. A policy that your proxy or CDN sets must allow it too. |
| Authorization requests | Forward `POST /admin/broadcasting/auth` to the application. A panel with tenants uses `/admin/{tenant}/broadcasting/auth`. The requests carry the panel's session and run its middleware. |
| Reverb's allowed origins | Permit the panel's host, which opens the connections. |

## Keep field focus working

A focus event carries a field's path, never its value. Reverb's `members` policy for client events, its default, lets a channel's members relay them; `none` turns off the focus avatars, while live data, notifications and presence keep working. [Laravel for Go's WebSockets guide](https://laravel.com/go/docs/0.x/websockets#client-events) covers `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM`.

## Understand the channel boundaries

A record's broadcast holds IDs and a deletion flag. Each browser reloads through its user's own scope and policy, and the tab that made the write doesn't receive it. The panel's channel names drop the path's outer slashes and write its inner ones as `;`, and a tenant's segment comes before the resource's.

Lists gather changes for two seconds before they refresh or count them. A notification carries its message on its recipient's channel, and presence shares each member's name and avatar with the others.

| Channel | Subscription rule |
|---|---|
| `halogen.{panel}.{resource}` | The resource policy's `ViewAny` lets the user in. |
| `halogen.{panel}.{resource}.{key}` and the record's presence | The user may view or edit the record within their scope. |
| `halogen-user.{key}` | The signed-in user's own notification channel. |

## Use polling without a Reverb connection

A `log` or `discard` connection, or a Reverb connection without a key, gives the browser no socket. Live lists then poll every 15 seconds, and the bell polls at its own interval. Presence and focus are unavailable. A configured server that can't be reached needs repair, and doesn't start polling.

## Troubleshooting

For unexpected polling, inspect the connection and the key that the application reads. For delayed updates, inspect the worker's backlog and the release it runs. For refused connections, inspect the network's reach, Reverb's allowed origins and every CSP header.

## See also

- How-to: [Set up broadcasting](../realtime/set-up.md)
- How-to: [Configure Content Security Policy](csp.md)
- How-to: [Broadcast a notification](../notifications/broadcast.md)
