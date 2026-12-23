---
title: Realtime
description: Keep lists, forms and dashboards up to date while several people work in the panel.
type: how-to
related:
  - panels/notifications
  - panels/collaboration
  - production/queues-and-files
  - shared/broadcasts
filament: Broadcasting
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
  php: Halogen\Panel
---

## Introduction

When several people work in the panel, one of them may be looking at an order that another has just shipped. If you turn on broadcasting, open pages hear about the change and update themselves:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/panel.go#panels/realtime/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/realtime/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

With this one line:

- A list shows a button that says how many records changed, and reloads when the user presses it.
- When a colleague saves, an open form updates the fields the user hasn't touched, and keeps what they typed.
- Counts in the sidebar are up to date, and so are the widgets that you [connect to a model](#widgets).
- [Notifications](notifications.md#broadcast) may reach every tab that a user has open.
- Users see [who else has a record open](#presence).

Halogen never sends the values of a record. It only says which records changed, who changed them and whether they were deleted. Each page then loads them again for its own user, so nobody receives a record they may not see.

## Setting up the server [#set-up]

Pages stay connected to a socket server called Reverb, which comes with Laravel.

:::rust
To run it on your computer, turn on the `reverb` feature of `laravel-rust` in your `Cargo.toml`, beside the one of your database. Then add the connection to your `.env` file:
:::

:::go
It is part of Laravel Go, so there is nothing to install. Add the connection to your `.env` file:
:::

::::php
This command adds the package and writes the connection to your `.env` file:

```bash
php artisan install:broadcasting --reverb
```

The panel brings its own browser code, so you may answer no when it offers to install Node dependencies. Your `.env` file then has these lines, with an ID, a key and a secret of its own:
::::

```ini
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Your application and Reverb must have the same ID, key and secret. Start Reverb and a [queue worker](../production/queues-and-files.md) beside your application:

:::rust
```bash
laravel reverb:start
laravel queue:work
```
:::

:::go
```bash
laravel reverb:start
laravel queue:work
```
:::

:::php
```bash
php artisan reverb:start
php artisan queue:work
```
:::

To see it work, open the panel in two tabs and ship an order in one of them. You may also send yourself a notification, which should appear in both:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/set-up-5]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/mark_as_shipped.go#panels/realtime/set-up-5]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/realtime/set-up-5]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

If nothing arrives, check that the worker is running, then read about the connection in :rust[[Laravel's documentation](https://laravel.com/rust/docs/0.x/broadcasting)]:go[[Laravel's documentation](https://laravel.com/go/docs/0.x/broadcasting)]:php[[Laravel's documentation](https://laravel.com/docs/reverb)].

## Going to production [#production]

On your server, use the public address of Reverb. It should be encrypted, like the rest of your site:

```ini
REVERB_HOST=ws.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

Halogen adds this address to the panel's security policy. If a proxy in front of your application has a policy of its own, allow the address there under `connect-src`. In Reverb, allow the address of every panel, including the ones of your tenants.:php[ You list them under `allowed_origins` in `config/reverb.php`.]

Before a page may listen, it asks your application at `POST /admin/broadcasting/auth`. Make sure your proxy passes that request on with its cookies. In a panel with tenants, the tenant is part of the address, as in `/admin/acme/broadcasting/auth`.

The queue worker must run in production as well. :rust[To give broadcasts a queue of their own, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`.]:go[To give broadcasts a queue of their own, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`.]:php[Broadcasts go through your default queue.] If a broadcast fails, the record is saved all the same.

:::warning
The secret is for your server only. Never send it to the browser.
:::

## Updating lists [#live-data]

### Refreshing without asking

By default, the user decides when a list reloads, so rows don't move while they read. If your team works through a list together, you may reload it at once using the :rust[`auto_refresh`]:go[`AutoRefresh`]:php[`autoRefresh`] method:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/refresh/orders.go#panels/realtime/live-data-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Refresh/OrderResource.php#panels/realtime/live-data-1]{meta='title="app/Admin/OrderResource.php"'}

The list keeps its search, filters, order and page.

### Following changes outside the panel

Halogen knows about everything that is saved in the panel. It can't know about an order that a customer places in your store. To tell it, send an event of your own on a private channel:

::include[../../rust/examples/shop/src/events.rs#panels/realtime/live-data-2]{meta='title="src/events.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/events/order_placed.go#panels/realtime/live-data-2]{meta='title="events/order_placed.go"'}

::include[../../php/examples/shop/docs/events/OrderPlaced.php#panels/realtime/live-data-2]{meta='title="app/Events/OrderPlaced.php"'}

Then let the table listen for it using :rust[`live_on_channel`]:go[`LiveOnChannel`]:php[`liveOnChannel`]:

::include[../../rust/examples/shop/docs/panels/tests/samples/realtime.rs#panels/realtime/live-data-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/storefront/orders.go#panels/realtime/live-data-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Storefront/OrderResource.php#panels/realtime/live-data-3]{meta='title="app/Admin/OrderResource.php"'}

Everyone who may list these records receives the event, so only put the ID in it. In a panel with tenants, the channel's name must contain `{tenant}`, so that each tenant only hears its own events. You can't start a name with `halogen.` or `halogen-`.

### Asking at intervals [#polling]

If your panel has no socket server, you may reload the list at intervals using :rust[`poll`]:go[`Poll`]:php[`poll`]:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-5]{meta='title="src/admin/resources/products.rs" preview="A Products list with a pause button above it."'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/products.go#panels/realtime/live-data-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Realtime/ProductResource.php#panels/realtime/polling]{meta='title="app/Admin/ProductResource.php"'}

The shortest interval is one second.

:::rust
The `polling_toggle` method adds a button, so that a user may pause it while they read. The browser remembers it. It only works together with `poll`.
:::

:::go
The `PollingToggle` method adds a button, so that a user may pause it while they read. The browser remembers it. It only works together with `Poll`.
:::

If the panel uses broadcasting but no socket server is set up, a list without an interval asks every 15 seconds. It doesn't do so when a connection that worked is lost.

Once the panel is connected to a socket server, its lists follow events instead, and :rust[the interval and the button have]:go[the interval and the button have]:php[the interval has] no effect. For changes that Halogen can't see, such as stock that another system updates, [send an event](#following-changes-outside-the-panel).

## Updating widgets [#widgets]

A widget reloads when records of a model change, if you name the model using :rust[`live`]:go[`Live`]:php[`live`]. In this example, the overview and the chart of orders by status follow the orders:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/dashboard.go#panels/realtime/live-data-6]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Realtime/ShopDashboard.php#panels/realtime/live-data-6]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

A table widget follows its own records without it. For numbers that don't come from a resource, use :rust[`poll`]:go[`Poll`]:php[`poll`] on the widget.

## Updating counts in the sidebar [#counts]

A [count in the sidebar](navigation.md#showing-a-count) follows the records of its resource, so there is nothing to add:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/badge/orders.go#panels/realtime/live-data-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Badge/OrderResource.php#panels/realtime/live-data-7]{meta='title="app/Admin/OrderResource.php"'}

## Seeing who else is here [#presence]

When two people have the same record open, each of them sees the picture and name of the other. You may choose what appears using :rust[`user_name_with`]:go[`UserNameFunc`]:php[`userNameUsing`] and :rust[`user_avatar_with`]:go[`UserAvatarFunc`]:php[`userAvatarUsing`]:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/presence-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/presence/admin/panel.go#panels/realtime/presence-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/realtime/presence-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[You may also show which field a colleague is in. Turn it on in Reverb:]:go[You may also show which field a colleague is in. Turn it on in Reverb:]:php[They also see which field a colleague is in. Reverb passes this on with the following setting, which is its default:]

```ini
REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members
```

Only the name of the field is sent, never what someone types. A field that a policy or a condition may hide is never shown this way. Without this setting, users still see who has the record open.

### When a colleague saves

If a colleague saves the record that you are editing, the fields you haven't touched take their values. Your own typing stays. If you both changed the same field, **Review changes** lets you choose. The page about [editing records](../resources/editing-records.md#stale-saves) explains this further.

If someone deletes the record, the page says so.

To write in the same text at the same time, use [collaborative editing](collaboration.md).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Broadcasting | `broadcasting` | `Broadcasting` | `broadcasting` | Tell open pages about changes. |
| List | `auto_refresh` | `AutoRefresh` | `autoRefresh` | Reload the list without asking the user. |
| Your own event | `live_on_channel` | `LiveOnChannel` | `liveOnChannel` | Follow changes outside the panel. |
| Interval | `poll` | `Poll` | `poll` | Reload at intervals. |
| Pause | `polling_toggle` | `PollingToggle` | | Let users pause the interval. |
| Widget | `live`, `poll` | `Live`, `Poll` | `live`, `poll` | Reload a widget when a model changes, or at intervals. |
| Identity | `user_name_with`, `user_avatar_with` | `UserNameFunc`, `UserAvatarFunc` | `userNameUsing`, `userAvatarUsing` | Choose how colleagues appear. |
