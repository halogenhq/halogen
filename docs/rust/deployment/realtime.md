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

Connect a broadcasting panel to a production Reverb service. Complete [broadcast setup](../realtime/set-up.md), then check both browser and server reachability.

## Enable broadcasting on the panel

`broadcasting()` supplies live-channel metadata. Event delivery also requires the configured broadcast connection and its queue worker.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
}
# fn main() {}
```

## Use a managed Reverb server

Set Reverb credentials and its public host, port and scheme. The secret signs server publications and stays out of page props; browsers receive the key and address. HTTPS selects secure WebSockets. The configured address must be reachable from both application and browser networks.

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
REVERB_HOST=ws.shop.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

## Run a worker for the broadcasts

Broadcasts become available after transaction commit and arrive when the worker delivers them. If other jobs delay updates, select a dedicated queue or connection through `BROADCAST_QUEUE` or `BROADCAST_QUEUE_CONNECTION`.

## Let the browsers connect

Forward channel authorization requests to the application, allow panel and tenant origins on Reverb, and inspect every CSP supplied by proxies or CDNs. Each enforced policy must permit the WebSocket origin. The panel adds its configured Reverb origin to `connect-src`.

| Part | Requirement |
|---|---|
| CSP | The panel adds the Reverb origin to `connect-src`. Any policy set by your proxy or CDN must allow it too. |
| Authorization requests | Forward `POST /admin/broadcasting/auth` through to the application. Tenant panels use `/admin/{tenant}/broadcasting/auth`, on the tenant host when domains are enabled. These requests use the panel's session and middleware. |
| Reverb origin restrictions | Permit the panel host and each tenant host that opens a connection. |

## Keep field focus working

Focus events contain field paths without values. Reverb’s `members` client-event policy permits channel members to relay them; `none` disables focus avatars while live data, notifications and presence remain available.

## Understand the channel boundaries

Record-change messages contain identifiers and a deletion flag. Browsers reload through their own scope and policy. The writing tab is excluded. Panel channel names remove outer slashes, replace inner slashes with semicolons and include a domain when configured; tenant segments precede resource segments.

Lists collect changes for two seconds before refreshing or counting. Notifications contain their message on the recipient channel, presence includes participant identity, and collaborative fields exchange content on separate private channels.

| Channel | Subscription rule |
|---|---|
| `halogen.{panel}.{resource}` | Resource `view_any` permits the user. |
| `halogen.{panel}.{resource}.{key}` and record presence | The scoped record can be opened for viewing or editing. |
| `halogen-user.{key}` | The authenticated user's own notification channel. |

## Use polling without a Reverb connection

A `log` or `discard` connection, or an empty Reverb key, supplies no browser socket connection. Live lists poll every 15 seconds; notifications use their configured interval. Presence and focus are unavailable. An unreachable configured server requires repair and does not select polling automatically.

## Troubleshooting

For unexpected polling, inspect the connection and key read by the server. For delayed updates, inspect worker backlog and release version. For connection refusals, inspect network reachability, origin restrictions and all CSP headers.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
