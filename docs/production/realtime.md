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

Keep a panel's lists, records, widgets and notifications live in production, over a Reverb server that the application publishes to and the browsers listen on.

Before you start: the panel broadcasts in development, as [Set up broadcasting](../realtime-and-collaboration/set-up.md) shows:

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

`laravel reverb:start` is a development server. In production, use a managed Reverb server, such as Laravel Cloud's, and give the application its credentials:

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
REVERB_HOST=ws.shop.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

The application publishes each broadcast to that host, signed with the secret. The panel hands each page the key, the host, the port and the scheme, never the secret, and the browser connects to the same host and port over `wss://` when the scheme is `https`. The browser and the server therefore reach Reverb at one address: a Reverb that the servers reach on a private address and the browsers on a public one needs that public address to work from the servers too.

The [Laravel for Rust broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting.md) and its [WebSockets guide](https://laravel.com/rust/docs/0.x/websockets.md) cover the connection itself.

## Run a worker for the broadcasts

The framework delivers broadcasts through the queue, so a broadcasting panel needs a [queue worker](workers.md#run-a-queue-worker). A write's broadcast reaches the browsers once a worker has run its job, after the write's transaction commits. A busy queue delays the live updates behind it: send broadcasts to a queue of their own with `BROADCAST_QUEUE`, or to another connection with `BROADCAST_QUEUE_CONNECTION`, and run a worker for it.

## Let the browsers connect

- **The Content Security Policy.** The panel adds the Reverb server's origin, such as `wss://ws.shop.example.com:443`, to its own policy's `connect-src`. A proxy or a CDN that sets a policy of its own must allow that origin too.
- **Channel authorization.** Each page authorizes its private channels at `POST /admin/broadcasting/auth`, behind the panel's own middleware and session. In a panel with tenants, it authorizes them at the tenant's own `POST /admin/{tenant}/broadcasting/auth`, on the tenant's host with tenant domains. A proxy in front of the application passes these through as it passes the pages.
- **Origins.** A Reverb server that accepts connections from some origins only lists the panel's host, and every tenant's host with tenant domains.

## Keep field focus working

On a record's edit page, each form tells the others which field its user is in, through a client event on the record's presence channel. It carries the field's path, never its value. Reverb relays client events from the channel's members by default (`REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members`). With `none`, the focus avatars stay off and the rest of realtime works: lists, live records, presence and notifications.

## What the panel broadcasts

After each write commits, Halogen sends `RecordsChanged` to every subscriber except the tab that wrote it. The event carries the panel, tenant, resource, record and actor keys, and a deletion flag. It carries no record field values. Browsers reload the record under their own user’s query scope and policy.

Other realtime features carry the data they need. Notifications send their message content on the recipient’s private channel. Presence shares each participant’s key, name and avatar. Collaborative fields synchronize their content over separate private channels.

| Channel | Who may subscribe |
|---|---|
| `halogen.{panel}.{resource}` | A user whom the resource's policy lets `view_any` |
| `halogen.{panel}.{resource}.{key}`, and its presence channel | A user who may open the record’s View page or its Edit page, within the resource’s query scope |
| `halogen-user.{key}` | The user whose key it is, for their notifications |

`{panel}` trims the path’s outer slashes and replaces inner slashes with `;`. It is `admin` for `/admin` and `root` for `/`. A panel on its own domain includes that domain, such as `admin.shop.example.com;admin`, so panels on different hosts use separate channels. In a panel with tenants it is followed by the tenant's slug, so a tenant's browsers hear only their own tenant's writes. A list gathers the changes that arrive for 2 seconds before it refreshes or counts them, so a bulk action's burst refreshes it once.

## When there is no Reverb connection

With `BROADCAST_CONNECTION=log`, `discard` or an empty Reverb key, the panel starts no WebSocket connection. Live lists poll every 15 seconds. Notifications use their configured polling interval. Presence and field focus are off. This fallback applies when the server has no usable Reverb configuration. If credentials remain configured but the WebSocket server becomes unreachable, repair the connection; the server still sends live-channel props.

## Troubleshooting

### Lists poll every 15 seconds instead of updating at once

The application's default broadcast connection isn't Reverb's, or `REVERB_APP_KEY` is empty. Check `BROADCAST_CONNECTION=reverb` and the `REVERB_*` variables in the server's environment.

### Updates arrive late, or only after a restart

No worker runs the broadcasts' queue, or the worker is behind other jobs. Run a worker for it, and restart workers on every deploy.

### The browser's console shows a refused websocket connection

A policy other than the panel's refuses the Reverb origin, or the browser can't reach `REVERB_HOST` on `REVERB_PORT`. Allow the origin in the proxy's own policy, and open the port to the browsers.

## See also

- How-to: [Set up broadcasting](../realtime-and-collaboration/set-up.md)
- How-to: [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md)
- How-to: [Content Security Policy](csp.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
