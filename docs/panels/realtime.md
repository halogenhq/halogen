---
title: Realtime
description: Connect the panel to Reverb, refresh lists and widgets after writes and show who else has a record open.
type: how-to
related:
  - panels/notifications
  - panels/collaboration
  - test-and-deploy/workers
  - shared/broadcasts
filament: Broadcasting
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

Enable broadcasting so a saved order can update another clerk's list, open form and dashboard.

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/panel.go#panels/realtime/1]{meta='title="admin/panel.go"'}

## Set up broadcasting [#set-up]

:::rust
Enable the `reverb` feature alongside the database feature in your application's `laravel-rust` dependency to run the local server. Call `broadcasting` on the panel provider.
:::

:::go
Laravel Go includes a local Reverb server. Call `Broadcasting` on the panel before registering it in `laravel.Options.Packages`.
:::

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/set-up-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/panel.go#panels/realtime/set-up-1]{meta='title="admin/panel.go"'}

:::rust
Set `BROADCAST_CONNECTION=reverb` in `.env`. Give the application and server the same `REVERB_APP_ID`, `REVERB_APP_KEY` and `REVERB_APP_SECRET`. For local HTTP use `REVERB_HOST=localhost`, `REVERB_PORT=8080` and `REVERB_SCHEME=http`.

Run `laravel reverb:start` alongside the application and a [queue worker](../test-and-deploy/workers.md). Check the [Laravel Rust connection settings](https://laravel.com/rust/docs/0.x/broadcasting) if the client can't subscribe.
:::

:::go
Configure the default connection before the application registers the panel. Set `BROADCAST_CONNECTION=reverb` and supply `REVERB_APP_ID`, `REVERB_APP_KEY` and `REVERB_APP_SECRET` in `.env`. For local HTTP use `REVERB_HOST=localhost`, `REVERB_PORT=8080` and `REVERB_SCHEME=http`.

Start `laravel reverb:start` and a [queue worker](../test-and-deploy/workers.md) beside the application. Check [Laravel Go broadcasting](https://laravel.com/go/docs/0.x/broadcasting) if jobs run but no message arrives.
:::

:::rust
Call `broadcast` with a user who has two tabs open. Check for the shipment [notification](notifications.md#broadcast) in both.
:::

:::go
Call `Broadcast` with the request context and recipient. Check for the shipment [notification](notifications.md#broadcast) in two open tabs.
:::

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/set-up-5]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/mark_as_shipped.go#panels/realtime/set-up-5]{meta='title="admin/mark_as_shipped.go"'}

## Run it in production [#production]

:::rust
Keep the panel provider's broadcasting call. Point Laravel Rust at [managed Reverb](https://laravel.com/rust/docs/0.x/websockets#production) using the public host, port `443` and `REVERB_SCHEME=https`. Keep the secret on the server.
:::

:::go
Keep broadcasting enabled on the deployed panel. Configure [managed Reverb](https://laravel.com/go/docs/0.x/websockets#production) before starting Laravel Go, with the public host, port `443` and `REVERB_SCHEME=https`. Keep the secret on the server.
:::

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/realtime-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/panel.go#panels/realtime/realtime-1]{meta='title="admin/panel.go"'}

:::rust
Run a worker for the broadcast queue. To isolate it, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`. A delivery failure leaves the committed record intact.

Allow the panel and tenant origins in Reverb. Allow the socket origin in every proxy `connect-src` policy. Forward `POST /admin/broadcasting/auth` with the session to Laravel Rust. Include the tenant segment on tenant routes.
:::

:::go
Forward `POST /admin/broadcasting/auth` to Laravel Go with the session and preserve any tenant prefix. Allow each panel origin in Reverb and the socket origin in every proxy `connect-src` policy.

Run workers on the connection and queue selected by `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`. A failed delivery leaves the committed record intact.
:::

## Live data

By default a list offers to refresh when another tab changes its records. Each reload runs the current search, filters, sort and page under the viewer’s access rules.

| Option | Rust | Go | Does |
|---|---|---|---|
| Immediate refresh | `auto_refresh` | `AutoRefresh` | Reloads rows without waiting for a click. |
| Application event | `live_on_channel` | `LiveOnChannel` | Listens for writes outside the panel. |
| Timer | `poll` | `Poll` | Reloads at intervals of at least one second. |
| Pause | `polling_toggle` | `PollingToggle` | Lets a viewer pause a configured timer. |
| Widget source | `live` | `Live` | Refreshes a widget when its source changes. |

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/refresh/orders.go#panels/realtime/live-data-1]{meta='title="admin/orders.go"'}

### Follow a storefront event

For storefront orders, publish an event on a private channel and subscribe the table. Send IDs alone. Anyone allowed to list a subscribing resource can join. Include `{tenant}` for tenant panels. Leave `halogen.` and `halogen-` names to the panel.

::include[../../rust/examples/shop/src/events.rs#panels/realtime/live-data-2]{meta='title="src/events.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/events/order_placed.go#panels/realtime/live-data-2]{meta='title="events/order_placed.go"'}

::include[../../rust/examples/shop/docs/panels/tests/samples/realtime.rs#panels/realtime/live-data-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/storefront/orders.go#panels/realtime/live-data-3]{meta='title="admin/orders.go"'}

### Poll for changes

For changes without events, poll. A broadcasting panel without socket settings polls lists every 15 seconds by default. Losing an established connection doesn't start that timer.

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/products.go#panels/realtime/live-data-5]{meta='title="admin/products.go"'}

Name the widget's source model. Compute navigation badges under the viewer's scope when the list changes.

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/dashboard.go#panels/realtime/live-data-6]{meta='title="admin/dashboard.go"'}

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/badge/orders.go#panels/realtime/live-data-7]{meta='title="admin/orders.go"'}

## Presence

Use :rust[`user_name_with` and `user_avatar_with`]:go[`UserNameFunc` and `UserAvatarFunc`] to identify colleagues on the record.

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/presence-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/presence/admin/panel.go#panels/realtime/presence-1]{meta='title="admin/panel.go"'}

Set `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members` for field focus markers. They carry field paths alone. Fields with conditional visibility omit these markers. Disabling client events removes the markers but keeps record presence. A remote save updates untouched fields and preserves local typing. Use [Review changes](../resources/lifecycle-hooks.md) when both editors changed the same value. A deletion shows a banner.
