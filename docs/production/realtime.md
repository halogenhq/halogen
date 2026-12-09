---
title: Run realtime in production
description: Connect a panel to production Reverb, run its broadcast queue and configure browser access and fallback polling.
type: how-to
related:
  - realtime-and-collaboration/set-up
  - realtime-and-collaboration/live-data
  - realtime-and-collaboration/presence
  - production/workers
  - production/csp
prerequisites:
  - realtime-and-collaboration/index
---

Connect a broadcasting panel to production Reverb so browsers receive committed changes and can reload live data.

Before you start: follow [Set up broadcasting](../realtime-and-collaboration/set-up.md) and verify the panel in development.

## Enable broadcasting on the panel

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

`broadcasting()` enables the panel's live-channel integration. Production also needs a Reverb connection and a worker to deliver events.

## Use a managed Reverb server

Use managed Reverb credentials in the production environment:

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
REVERB_HOST=ws.shop.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

The framework's `reverb:start` server is intended for development. Its [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting.md) and [WebSockets guide](https://laravel.com/rust/docs/0.x/websockets.md) cover managed connections.

The application signs publications with the secret. Page props expose only the key, host, port and scheme. With `https`, browsers connect through `wss://`. Both browser and application use the configured address, so that address must be reachable from both networks.

## Run a worker for the broadcasts

Run a [queue worker](workers.md#run-a-queue-worker) for broadcasts. Events become available after the write's transaction commits and reach browsers when the worker delivers them.

If other jobs delay delivery, select a dedicated queue with `BROADCAST_QUEUE` or connection with `BROADCAST_QUEUE_CONNECTION`, then run a worker for it.

## Let the browsers connect

Check each part of the connection path:

| Part | Requirement |
|---|---|
| CSP | The panel adds the Reverb origin to `connect-src`. Any policy set by your proxy or CDN must allow it too. |
| Authorization requests | Forward `POST /admin/broadcasting/auth` through to the application. Tenant panels use `/admin/{tenant}/broadcasting/auth`, on the tenant host when domains are enabled. These requests use the panel's session and middleware. |
| Reverb origin restrictions | Permit the panel host and each tenant host that opens a connection. |

## Keep field focus working

Edit pages exchange the focused field's path over the record's presence channel. These client events carry no field values.

Reverb's `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members` default lets channel members relay them. With `none`, focus avatars are disabled; live lists, records, notifications and presence still work.

## Understand the channel boundaries

After a committed write, `RecordsChanged` identifies the panel, tenant, resource, record and actor, with a deletion flag. It excludes record field values and the writing tab. Each receiving browser reloads through its own user's scope and policy.

| Channel | Subscription rule |
|---|---|
| `halogen.{panel}.{resource}` | Resource `view_any` permits the user. |
| `halogen.{panel}.{resource}.{key}` and record presence | The scoped record can be opened for viewing or editing. |
| `halogen-user.{key}` | The authenticated user's own notification channel. |

The panel segment removes outer path slashes and replaces inner slashes with `;`: `/admin` becomes `admin`, and `/` becomes `root`. A domain-qualified panel includes its domain, such as `admin.shop.example.com;admin`. Tenant channels append the tenant slug before the resource segment.

A list gathers changes for two seconds before refreshing or counting them. Notifications carry their message content on the recipient's channel. Presence includes participant keys, names and avatars. Collaborative fields exchange document content on separate private channels.

## Use polling without a Reverb connection

When the default connection is `log` or `discard`, or the Reverb key is empty, the server supplies no WebSocket connection. Live lists poll every 15 seconds, notifications use their configured polling interval, and presence and field focus are disabled.

Configured credentials don't turn an unreachable Reverb server into this fallback. Repair that connection; the server continues supplying live-channel props while its configuration remains usable.

## Troubleshooting

### Lists poll every 15 seconds instead of updating at once

Check that the server reads `BROADCAST_CONNECTION=reverb` and a nonempty `REVERB_APP_KEY`.

### Updates arrive late, or only after a restart

Check the worker for the broadcast queue, its backlog and the code it is running. Restart workers on deployment.

### The browser's console shows a refused websocket connection

Check reachability of `REVERB_HOST` and `REVERB_PORT`, then inspect every CSP header for a policy that excludes that origin.

## See also

- How-to: [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md)
- How-to: [Content Security Policy](csp.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
