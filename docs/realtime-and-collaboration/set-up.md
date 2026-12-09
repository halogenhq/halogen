---
title: Set up broadcasting
description: Connect a panel to Reverb, run its broadcast queue, and authorize the private channels that keep open pages current.
type: how-to
related:
  - realtime-and-collaboration/live-data
  - realtime-and-collaboration/presence
  - production/realtime
  - testing/events-and-notifications
prerequisites:
  - realtime-and-collaboration
---

Connect the shop's panel to Reverb so team members see each other's saves on their open pages.

Before you start: read [Realtime and collaboration](index.md) for the relationship between broadcasts and page reloads.

## Turn broadcasting on

Add `Panel::broadcasting()` to your panel:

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

The panel broadcasts a `RecordsChanged` after a create, update, delete, record action or bulk action commits. It sends through the application's default broadcast connection to every subscribed browser except the tab that wrote. The event contains the panel, tenant segment where applicable, resource slug, record key, writer's key and deletion flag. Receiving pages reload through their own users' access checks.

These broadcasts come from the panel's [write events](../core-concepts/writes.md). Writes made through jobs or other application routes need an application event; see [Refresh a list on your own event](live-data.md#refresh-a-list-on-your-own-event).

## Connect to Reverb

Enable Laravel for Rust's `reverb` feature to run a local Reverb server:

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "reverb"] }
```

Set the connection and application credentials in `.env`:

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Start the server in a separate terminal:

```shell
laravel reverb:start
```

Signed-in panel pages receive the public key, host, port and scheme. The secret stays on the server. The browser loads `pusher-js` when it subscribes, and the panel allows the Reverb origin in its Content Security Policy's `connect-src`. The framework's [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting.md) and [WebSockets guide](https://laravel.com/rust/docs/0.x/websockets.md) describe the connection settings.

A default connection other than Reverb, or a Reverb connection with an empty key, supplies no browser connection. A broadcasting panel then polls lists every 15 seconds. Forms and badges load with the page; widgets use any polling interval you configure. A configured socket disconnecting doesn't turn on this fallback.

## Run a queue worker

Record-change broadcasts wait on the queue. Run a worker so committed saves reach other browsers. `laravel dev` starts a worker with the application; run `laravel reverb:start` alongside it. For deployment, follow [Run realtime in production](../production/realtime.md).

A failed broadcast is reported to the error log. The committed write remains saved.

## Know the channels

The panel authorizes subscriptions at `POST {panel}/broadcasting/auth` through its own middleware stack. Each channel checks access to the resource, record or page it serves:

| Channel | Purpose | Who may subscribe |
|---|---|---|
| `halogen.{panel}.{resource}` | Resource lists, widgets and badges | Users allowed by `view_any` |
| `halogen.{panel}.{resource}.{key}` | Record changes and discussion messages | Users who may open the record's View or edit page within their query scope |
| `presence-halogen.{panel}.{resource}.{key}` | Editors present and their focused fields | Users allowed on the record channel |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | A collaborative field's document updates | Users who may update the record and write the field |
| `halogen.{panel}.{page}` | A page's discussion messages | Users who may open the page |
| `halogen-user.{key}` | Broadcast notifications | The user with that key |

Channel names in the table omit the transport's `private-` prefix; presence names include `presence-`.

The panel segment is its path with outer slashes removed and inner slashes replaced by `;`: `/admin` becomes `admin`, and `/` becomes `root`. A panel on its own domain includes that domain: `ops.example.com;admin`. Resource slugs use the same slash replacement for cluster paths.

A record channel uses the primary key, even when its URL uses another column. Order 42 therefore uses `halogen.admin.orders.42` when its order number changes. A key containing a dot or an unsupported channel character, such as a space, has no record channel. Its list still receives resource broadcasts, but its edit form isn't live.

## Broadcast under tenants

A [tenant](../panels/tenancy.md) adds its URL segment after the panel segment: `halogen.admin.acme.orders`. The page authorizes through `POST {panel}/{tenant}/broadcasting/auth`, on the tenant's host for tenant domains.

This endpoint identifies the tenant, checks membership and authorizes only that tenant's channels. The panel endpoint without a tenant authorizes only the user's notification channel. Configure proxies to pass tenant authorization paths through alongside tenant pages.

## Send a notification to open tabs

Use `Notification::broadcast(&user)` to show a toast in the user's open panel tabs and refresh the bell count:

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

A closed tab misses the broadcast. Store the notification in the database too when it must wait for the user. A missing broadcast connection or queue failure returns an error without broadcasting. [Broadcast notifications](../notifications/broadcast.md) covers notification actions and database delivery.

## Troubleshooting

### The list never shows the refresh pill

Check `BROADCAST_CONNECTION=reverb`, a nonempty `REVERB_APP_KEY`, the running Reverb server and the queue worker. A waiting broadcast can't reach the browser until a worker delivers it. Guest pages don't receive the signed-in connection.

### The browser's console shows a 403 on `broadcasting/auth`

Check the resource's `view_any` or the record's View and edit access. Under tenancy, also check that the request reaches the tenant endpoint; a proxy path rewrite can send it to the panel endpoint.

### The socket is blocked by the Content Security Policy

Check whether a proxy supplies another policy. Its `connect-src` must allow the Reverb origin too.

## See also

- Guide: [Keep lists, records and widgets live](live-data.md)
- Guide: [Show who else is editing](presence.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Reference: [Routes](../reference/routes.md)
