---
title: Realtime
description: Keep lists, forms and dashboards up to date while several people work in the panel.
---

## Introduction

If several people work in the panel, one of them may be looking at an order that another has just shipped. Turn on broadcasting, and open pages hear about the change and update themselves:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/set-up/admin/panel.go#panels/realtime/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/realtime/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

This changes several things at once:

- A list shows a button that says how many records changed, and reloads when the user presses it.
- When a colleague saves, an open form updates the fields the user hasn't touched, and keeps what they typed.
- Counts in the sidebar stay up to date, and so do the widgets that you [connect to a model](#widgets).
- [Notifications](notifications.md#broadcast) may reach every tab that a user has open.
- Users see [who else has a record open](#presence).

Halogen never broadcasts the values of a record. It only says which records changed, who changed them and whether they were deleted. Each page then loads them again for its own user, so nobody receives a record they may not see.

## Setting up the server [#set-up]

Pages stay connected over a WebSocket to a server called Reverb, which :rust[comes with Laravel]:go[comes with Laravel]:php[is a package of Laravel's].

:::rust
To run it on your computer, turn on the `reverb` feature of `laravel-rust` in your `Cargo.toml`, beside the one of your database. Then add the connection to your `.env` file:
:::

:::go
It is part of Laravel Go, so there is nothing to install. Add the connection to your `.env` file:
:::

:::php
Install it with its two config files:

```bash
composer require laravel/reverb
php artisan reverb:install
```

The second command also adds the connection to your `.env` file. It looks like this:
:::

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

::include[../../php/examples/shop/docs/app/Realtime/ShippingNews.php#panels/realtime/set-up-5]{meta='title="app/Admin/ShippingNews.php"'}

If nothing arrives, run :rust[`laravel halogen:doctor`]:go[`laravel halogen:doctor`]:php[`php artisan halogen:doctor`] with the settings of that server. Outside `local` and `testing`, it says when the broadcast connection names no Reverb server, and Halogen works with no other kind. Then check that the worker is running, and read about the connection in :rust[[Laravel's documentation](https://laravel.com/rust/docs/0.x/broadcasting)]:go[[Laravel's documentation](https://laravel.com/go/docs/0.x/broadcasting)]:php[[Laravel's documentation](https://laravel.com/docs/broadcasting)].

## Going to production [#production]

On your server, use the public address of Reverb. It should be encrypted, like the rest of your site:

```ini
REVERB_HOST=ws.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

Halogen adds this address to the panel's security policy. If a proxy in front of your application has a policy of its own, allow the address there under `connect-src`. In Reverb, allow the address of every panel, including the ones of your tenants.

Your application sends its broadcasts to the same address. Your servers must therefore reach `ws.example.com` too, and not only the browser. In Docker, for example, give the container that answers it this name as a network alias.

Before a page may listen, it asks your application at `POST /admin/broadcasting/auth`. Make sure your proxy passes that request on with its cookies. In a panel with tenants, the tenant is part of the address, as in `/admin/acme/broadcasting/auth`.

The queue worker must run in production as well.:rust[ To give broadcasts a queue of their own, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`.]:go[ To give broadcasts a queue of their own, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`.] If a broadcast fails, the record is saved all the same.

:::warning
The secret is for your server only. Never send it to the browser.
:::

## Updating lists [#live-data]

### Refreshing without asking

By default, the user decides when a list reloads, so rows don't move while they read. If your team works through a list together, you may reload it at once using the :rust[`auto_refresh`]:go[`AutoRefresh`]:php[`autoRefresh`] method:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/refresh/orders.go#panels/realtime/live-data-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/OrderResource.php#panels/realtime/live-data-1]{meta='title="app/Admin/OrderResource.php"'}

The list keeps its search, filters, order and page.

The panel doesn't start if a list uses this method and the panel has no [broadcasting](#set-up). The same is true for a list that [follows your own events](#following-changes-outside-the-panel).

### Following changes outside the panel

Halogen knows about everything that is saved in the panel. It can't know about an order that a customer places in your store. To tell it, send an event of your own on a private channel:

::include[../../rust/examples/shop/src/events.rs#panels/realtime/live-data-2]{meta='title="src/events.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/events/order_placed.go#panels/realtime/live-data-2]{meta='title="events/order_placed.go"'}

::include[../../php/examples/shop/docs/events/OrderPlaced.php#panels/realtime/live-data-2]{meta='title="app/Events/OrderPlaced.php"'}

Then let the table listen for it using :rust[`live_on_channel`]:go[`LiveOnChannel`]:php[`liveOnChannel`]:

::include[../../rust/examples/shop/docs/panels/tests/samples/realtime.rs#panels/realtime/live-data-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/storefront/orders.go#panels/realtime/live-data-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Storefront/OrderResource.php#panels/realtime/live-data-3]{meta='title="app/Admin/OrderResource.php"'}

:::warning
Everyone who may list these records receives the event, so only put the ID in it.
:::

In a panel with tenants, the channel's name must contain `{tenant}`, so that each tenant only hears its own events. You can't start a name with `halogen.` or `halogen-`.

### Asking at intervals [#polling]

You may also reload a list at intervals, for a panel without a socket server or for the times when the server can't be reached. Use :rust[`poll`]:go[`Poll`]:php[`poll`]:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-5]{meta='title="src/admin/resources/products.rs" preview="A Products list with a pause button above it."'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/products.go#panels/realtime/live-data-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Polling/ProductResource.php#panels/realtime/live-data-5]{meta='title="app/Admin/ProductResource.php"'}

The shortest interval is one second.

The :rust[`polling_toggle`]:go[`PollingToggle`]:php[`pollingToggle`] method adds a button, so that a user may pause it while they read. The browser remembers it. It only works together with :rust[`poll`]:go[`Poll`]:php[`poll`].

If the panel uses broadcasting, its lists follow events while the browser is connected to the socket server. The interval and the button then have no effect. For changes that Halogen can't see, such as stock that another system updates, [send an event](#following-changes-outside-the-panel).

### When the connection is lost [#connection-lost]

If the browser can't reach the socket server, the page asks at intervals until the connection is back. A list uses its own interval, or 15 seconds without one. A widget uses the interval of its :rust[`poll`]:go[`Poll`]:php[`poll`], and [discussions](collaboration.md#discussions) and [background runs](../actions/queued-actions.md#following-and-cancelling-a-run) ask too. An open form, the counts in the sidebar and a widget without an interval wait for the connection.

Once it is back, the page loads everything that it may have missed and follows events again. Each tab does so at a random moment within 15 seconds, so that a restart of Reverb doesn't bring a request from every open tab at once.

## Updating widgets [#widgets]

A widget reloads when records of a model change, if you name the model using :rust[`live`]:go[`Live`]:php[`live`]. In this example, the overview and the chart of orders by status follow the orders:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/admin/dashboard.go#panels/realtime/live-data-6]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Realtime/ShopDashboard.php#panels/realtime/live-data-6]{meta='title="app/Admin/ShopDashboard.php"'}

A table widget follows its own records without it. For numbers that don't come from a resource, use :rust[`poll`]:go[`Poll`]:php[`poll`] on the widget.

## Updating counts in the sidebar [#counts]

A [count in the sidebar](navigation.md#showing-a-count) follows the records of its resource, so there is nothing to add:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/live-data-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/live-data/badge/orders.go#panels/realtime/live-data-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Badge/OrderResource.php#panels/realtime/live-data-7]{meta='title="app/Admin/OrderResource.php"'}

## Seeing who else is here [#presence]

If two people have the same record open, each of them sees the picture and name of the other. You may choose what appears using :rust[`user_name_with`]:go[`UserNameFunc`]:php[`userNameUsing`] and :rust[`user_avatar_with`]:go[`UserAvatarFunc`]:php[`userAvatarUsing`]:

::include[../../rust/examples/shop/docs/panels/src/realtime.rs#panels/realtime/presence-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/realtime/presence/admin/panel.go#panels/realtime/presence-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/realtime/presence-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may also show which field a colleague is in. :rust[Turn it on in Reverb:]:go[Turn it on in Reverb:]:php[Reverb allows it by default, with this setting:]

```ini
REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members
```

Only the name of the field is sent, never what someone types. A field that a policy or a condition may hide is never shown this way. Without this setting, users still see who has the record open.

### When a colleague saves

If a colleague saves the record that you are editing, the fields you haven't touched take their values. Your own typing stays. If you both changed the same field, **Review changes** lets you choose. The page about [editing records](../resources/editing-records.md#stale-saves) explains this further.

If someone deletes the record, the page says so.

To write in the same text at the same time, use [collaborative editing](collaboration.md).

## Available methods

These methods keep open pages up to date.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Broadcasting | `broadcasting` | `Broadcasting` | `broadcasting` | Tell open pages about changes. |
| List | `auto_refresh` | `AutoRefresh` | `autoRefresh` | Reload the list without asking the user. |
| Your own event | `live_on_channel` | `LiveOnChannel` | `liveOnChannel` | Follow changes outside the panel. |
| Interval | `poll`, `polling_toggle` | `Poll`, `PollingToggle` | `poll`, `pollingToggle` | Reload at intervals, and let users pause it. |
| Widget | `live`, `poll` | `Live`, `Poll` | `live`, `poll` | Reload a widget when a model changes, or at intervals. |
| Identity | `user_name_with`, `user_avatar_with` | `UserNameFunc`, `UserAvatarFunc` | `userNameUsing`, `userAvatarUsing` | Choose how colleagues appear. |
