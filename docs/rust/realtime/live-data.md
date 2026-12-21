---
title: Keep lists, records and widgets live
description: Choose refresh pills, automatic list reloads, your own broadcast events, live widgets and badges, or polling for data that changes outside the panel.
type: how-to
related:
  - realtime/set-up
  - realtime/presence
  - widgets/stats
  - tables
  - testing/events-and-notifications
prerequisites:
  - realtime
---

Keep order lists and dashboard counts current while staff work. [Broadcasting](set-up.md) covers writes through the panel. For orders placed at the storefront, have the list follow a checkout event. Choose polling when the panel has no Reverb connection.

## Refresh a list at once

The default **3 updated · Refresh** control lets users finish reading or selecting rows before the list moves. For a shared shipping queue, call `Table::auto_refresh` to reload as soon as a change arrives, and at most once every two seconds.

This `OrderResource` edits the order number and lists it beside a status badge. Staff can search the number while the list follows other people's saves.

::include[../../../rust/examples/shop/docs/realtime/src/live_data.rs#realtime/live-data/1]{meta='title="src/admin/resources/orders.rs"'}

Each reload reapplies the viewer's policy, scope and column visibility. The list keeps its search, filters, sort and page. Infinite lists restart at the first page because Inertia merges their rows.

## Follow your own event

Declare an `OrderPlaced` event for the storefront's checkout. Derive `laravel::event::Event` and broadcast the order ID on the private `storefront.orders` channel.

::include[../../../rust/examples/shop/src/events.rs#realtime/live-data/2]{meta='title="src/events.rs"'}

Dispatch `OrderPlaced { order_id: order.id }.dispatch().await?` when checkout saves the order. See [Laravel Rust broadcasting](https://laravel.com/rust/docs/0.x/broadcasting#broadcasting-events).

In the order resource's `table` method, import `crate::events::OrderPlaced`. Give `Table::live_on_channel` the event type and channel without the `private-` prefix.

::include[../../../rust/examples/shop/docs/realtime/tests/samples/live_data.rs#realtime/live-data/3]{meta='title="src/admin/resources/orders.rs"'}

This table counts each event as one change behind **Refresh**. Add `auto_refresh` for immediate reloads. The resource's navigation badge and widgets following orders also refresh.

Repeat `live_on_channel` for each event. The listener uses the name from the derive, either the declared `name` or the struct name. A separate `broadcast_as` implementation that changes the name won't match.

The panel authorizes subscribers through `view_any` on a resource whose list follows the channel. All subscribers get the same payload. Send identifiers only and let each browser reload the rows it can read.

### Events under tenants

For [tenants](../tenancy/index.md), include `{tenant}` once in the channel name. On `/admin/acme/orders` the list resolves `orders.{tenant}` to `orders.acme`. An event broadcasting on `orders.{store}` must supply `acme` in its `store` field.

`POST {panel}/{tenant}/broadcasting/auth` checks membership and rejects subscriptions to another tenant's channel.

### Channels the panel refuses

Use dot-separated segments and leave Halogen's channel names reserved. Only `{tenant}` can vary. A boot error identifies the resource and shows the offending channel.

```text
OrderResource's list follows the channel `halogen.orders`, which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`
OrderResource's list follows the channel `orders.{order}`, whose `{order}` the list can't fill: name it with fixed segments and `{tenant}`
OrderResource's list follows the channel `orders/placed`, which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots
OrderResource's list follows the channel `orders`, which every tenant's lists would share: add the tenant's segment, as `orders.{tenant}`
OrderResource's list follows the channel `orders.{tenant}`, whose `{tenant}` a panel without tenants has none of: drop it
OrderResource's list follows the channel `orders.{tenant}.{tenant}`, which holds `{tenant}` twice: keep one
```

## Poll data that changes outside the panel

To check stock every 30 seconds, import `std::time::Duration` and set `poll` on the product table. Include `polling_toggle` so the user can pause the timer.

::include[../../../rust/examples/shop/docs/realtime/src/live_data.rs#realtime/live-data/5]{meta='title="src/admin/resources/products.rs"'}

The browser remembers the pause per user. A toggle without polling fails the boot check. Each tick runs a request and a list query, so weigh the query cost against how long a count can wait.

A list with configured broadcasting uses its channels exclusively. Halogen leaves the polling interval and toggle off the page. If an inventory script updates stock directly, [dispatch an event](#follow-your-own-event) for connected lists.

## Follow a widget's sources

`ShopDashboard` implements `PanelPage` at the panel root and `Dashboard` with no filters. Import the three widgets from `crate::admin::widgets`. Mark the overview and status chart as live for `Order`.

::include[../../../rust/examples/shop/docs/realtime/src/live_data.rs#realtime/live-data/6]{meta='title="src/admin/dashboard.rs"'}

`ShopOverview` loads eagerly. It and `OrdersByStatus` reload on order writes and the events the orders list follows. `RevenuePerWeek` has no live source in this declaration. Halogen doesn't infer dependencies from queries.

A table widget follows its resource automatically. A live widget uses its polling interval only without a broadcast connection.

## Keep navigation counts current

Define `navigation_badge` on `OrderResource`. The async method takes `&User` and counts pending orders through `Self::scoped_query`. A positive count gets a warning badge. Zero returns `None`.

::include[../../../rust/examples/shop/docs/realtime/src/live_data.rs#realtime/live-data/7]{meta='title="src/admin/resources/orders.rs"'}

An unscoped count could reveal orders the viewer can't read. Every write of a resource that has a badge tells the panel's navigation channel, and the sidebar's badges reload together on it and on the events that their resources' lists follow. A page authorizes that channel once, however many badges it shows, and each reload counts every badge again under the viewer's access, at most once every two seconds. [Know the channels](set-up.md#know-the-channels) says what that channel tells someone who can't list orders.

Sub-navigation badges load after the page opens. A [nested resource](../../resources/relation-managers.md#nested-resources) follows changes under the current parent. In a [cluster](../panels/clusters.md), each member's badge follows its resource for viewers with `view_any`.

## Keep open records current

Edit forms merge saves independently of `auto_refresh`. Unchanged fields take the saved values. Local input survives and competing edits require review. See [How a form merges saves](presence.md#take-the-others-saves).

## See also

- How-to: [Set up broadcasting](set-up.md)
- Reference: [Stats widgets](../../widgets/stats.md)
- How-to: [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
