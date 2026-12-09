---
title: Set up broadcasting
description: Connect a panel to Reverb so each write reaches the other browsers that show it, with private channels the panel authorizes per user.
type: how-to
related:
  - realtime-and-collaboration/live-data
  - realtime-and-collaboration/presence
  - production/realtime
  - testing/events-and-notifications
prerequisites:
  - realtime-and-collaboration
---

Send each write of the panel to the other browsers that show what it changed, so the shop's team sees one another's work without reloading.

Before you start: read [Realtime and collaboration](index.md) for what goes over the socket and what doesn't.

## Turn broadcasting on

`Panel::broadcasting()` broadcasts each write of the panel once it commits: a record created, updated or deleted, and an action run on one record or on a selection.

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

The panel's listeners hear its [write events](../core-concepts/writes.md) and send a `RecordsChanged` through the application's default broadcast connection, to every browser but the tab that wrote. It carries the panel, the resource's slug, the record's key, the key of the user who wrote, and whether the write deleted the record. Each page that shows the record reloads it from the server as its own user.

Only the panel's own writes broadcast. An order that the storefront's checkout or a job writes outside the panel shows when each page next loads it; [Refresh a list on your own event](live-data.md#refresh-a-list-on-your-own-event) covers those.

## Connect to Reverb

The panel connects browsers when the default broadcast connection is Reverb's and has a key. In development, run Laravel for Rust's local Reverb server, which the `reverb` feature of `laravel-rust` adds:

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "reverb"] }
```

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

```shell
laravel reverb:start
```

Each signed-in page of the panel carries the key, host, port and scheme, never the secret, and connects with `pusher-js`, which loads only on pages that subscribe. The panel adds the Reverb server's origin to its Content Security Policy's `connect-src`, so you don't write a policy for it. The framework's [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting.md) and [WebSockets guide](https://laravel.com/rust/docs/0.x/websockets.md) cover every Reverb setting.

With any other connection, such as `log` or `discard`, or a Reverb connection without a key, the pages connect to nothing. A broadcasting panel's list polls every 15 seconds instead, and forms, widgets and badges load with the page.

## Run a queue worker

Broadcasts go through the queue, so a write reaches the other browsers once a worker has run its broadcast. `laravel dev` starts a worker beside the application; run `laravel reverb:start` in another terminal. In production, run a worker and a managed Reverb server, as [Run realtime in production](../production/realtime.md) describes.

A broadcast that fails is reported to the error log, and the write, which committed, stands.

## Know the channels

The channels are private, and the panel authorizes them at `POST {panel}/broadcasting/auth`, behind its own middleware, never the application's `web` group. Each subscription asks the same policies as the page it serves:

| Channel | Carries | Who may subscribe |
|---|---|---|
| `halogen.{panel}.{resource}` | The writes of the resource's records, for its lists, widgets and badge | A user whom the resource's policy lets `view_any` |
| `halogen.{panel}.{resource}.{key}` | The writes of one record, for its open forms, and its discussion's messages | A user who may open the record's View or edit page |
| `presence-halogen.{panel}.{resource}.{key}` | Who has the record's edit form open, and the field each is in | The same users as the record's channel |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | The edits of a collaborative field's document | A user who may update the record and write the field |
| `halogen.{panel}.{page}` | The messages of a page's discussion | A user who may open the page |
| `halogen-user.{key}` | The user's broadcast notifications | The user whose key it is |

`{panel}` is the panel's path without its slashes, `admin` for `/admin`, after its domain when it has one (`ops.example.com;admin`), so two panels that share a path on two hosts broadcast apart. `{resource}` is the resource's slug, with a cluster's `/` written `;`. `{key}` is the record's primary key, which stays the same when a save changes its route key: an order's channel is `halogen.admin.orders.42`, not its number. These channel names omit the transport's `private-` prefix, except for the presence channel shown with `presence-`. A record whose key holds a dot or a character that a channel's name can't hold, such as a space, has no channel of its own, and its edit form isn't live.

## Broadcast under tenants

In a panel with [tenants](../panels/tenancy.md), `{panel}` is followed by the tenant's segment, as `admin.acme`, so a write under one store reaches that store's pages alone. Each page asks its tenant's own endpoint, `POST {panel}/{tenant}/broadcasting/auth`, on the tenant's host with a tenant domain. It identifies the tenant and checks that the user belongs to it, as every request under the tenant does, and authorizes that tenant's channels alone. The panel's own endpoint authorizes the user's channel only.

A proxy in front of the application passes the tenant endpoints through as it passes the pages.

## Send a notification to open tabs

`Notification::broadcast(&user)` shows a notification as a toast in each tab of the panel that the user has open, on their user channel, and reloads the count of their bell. A closed tab misses it, so a notification that must wait for the user also goes to the database:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Notification, Status};

use crate::models::{Order, User};

/// Tells the admin who took the order that it left the warehouse.
pub async fn tell_shipped(order: &Order, admin: &User) -> laravel::Result<()> {
    Notification::new(format!("Order #{} shipped", order.number))
        .status(Status::Success)
        .broadcast(admin)
        .await
}
# fn main() {}
```

It fails, and broadcasts nothing, when the broadcast connection isn't configured or the queue fails. [Broadcast notifications](../notifications/broadcast.md) covers its actions and the database half.

## Troubleshooting

### The list never shows the refresh pill

The page isn't connected. Check that `BROADCAST_CONNECTION` is `reverb` and `REVERB_APP_KEY` is set, that `reverb:start` runs, and that a queue worker runs: without the worker, the broadcast waits on the queue. A page connects only for a user whom the panel lets in, so a guest page polls.

### The browser's console shows a 403 on `broadcasting/auth`

The user may not subscribe to that channel: the resource's `view_any`, or the record's View or edit access, refuses them. Under a tenant, the page asked the panel's endpoint rather than the tenant's, which a proxy that rewrites paths can cause.

### The socket is blocked by the Content Security Policy

A proxy sets a policy of its own over the panel's. Allow the Reverb server's origin in that policy's `connect-src` too.

## See also

- Guide: [Keep lists, records and widgets live](live-data.md)
- Production: [Run realtime in production](../production/realtime.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Reference: [Routes](../reference/routes.md)
