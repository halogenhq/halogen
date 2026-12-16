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

Connect your [broadcasting panel](../realtime/set-up.md) to Reverb and verify that a committed change reaches a second browser. The application publishes the event and the browser subscribes to the channel.

## Enable broadcasting on the panel

Call `broadcasting()` on the panel that serves the live pages. This `panel()` function uses `AdminPolicy::view_panel` and the React renderer.

::include[../../../rust/examples/shop/docs/deployment/src/realtime.rs#deployment/realtime/1]{meta='title="src/admin/mod.rs"'}

The panel supplies connection metadata to the browser. Configure the publishing connection and a worker to deliver the events.

## Use a managed Reverb server

Use the service's app ID, key and secret. Set a host and port reachable from both the server and the team's browsers.

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
REVERB_HOST=ws.shop.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

With `https` the browser uses a secure WebSocket. Page props carry the key and address. Keep the signing secret on the server.

## Run a worker for the broadcasts

A committed write makes its broadcast available to the queue. The [worker](workers.md#run-a-queue-worker) delivers it. If long jobs delay events, use `BROADCAST_QUEUE` or `BROADCAST_QUEUE_CONNECTION` and run a worker for that destination.

## Let the browsers connect

Check each part of the connection separately.

| Part | What to configure |
|---|---|
| Channel authorization | Forward `POST /admin/broadcasting/auth` to the application with the panel session. For tenants use `/admin/{tenant}/broadcasting/auth` and the tenant host where applicable. |
| Reverb | Allow the panel origin and each tenant origin that connects. |
| [Content Security Policy](csp.md) | The panel adds the Reverb origin to `connect-src`. Allow the socket origin in every enforced proxy or CDN policy too. |

## Keep field focus working

Set Reverb's client-event policy to `members` for field focus avatars. These events carry field paths without values. With `none`, focus avatars disappear while presence, live data and notifications still work.

## Understand the channel boundaries

A change message carries identifiers and a deletion flag. Other tabs reload through their own resource scope and policy. The writing tab is excluded. A list that refreshes itself reloads at most once every two seconds.

| Channel | Who can subscribe |
|---|---|
| `halogen.{panel}.{resource}` | Users who pass `view_any`. |
| `halogen.{panel}.{resource}.{key}` and record presence | Users who can view or edit that scoped record. |
| `halogen-user.{key}` | The signed-in recipient. |

The panel segment drops outer slashes, replaces inner slashes with semicolons and includes a configured domain. Tenant segments come before the resource.

Notifications include their message on the recipient channel. Presence identifies participants. Collaborative fields exchange content over separate private channels.

## Use polling without a Reverb connection

A `log` or `discard` connection or an empty Reverb key leaves the browser without socket settings. Live lists then poll every 15 seconds and notifications use their configured interval. Presence and focus need a connection.

## Troubleshooting

For unexpected polling, check the connection and key the application loaded. For late updates, check worker versions and backlog. A configured server that becomes unreachable doesn't automatically select polling. Check network access, allowed origins and each policy header.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
