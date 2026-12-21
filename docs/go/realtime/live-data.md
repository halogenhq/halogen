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

Keep the team's order lists, counts and dashboards in step with the records they show. A panel that [broadcasts](set-up.md) tells every open list of a resource about each write that the panel makes to its records, and the list reloads under each viewer's own policy and query scope. Writes that happen elsewhere, such as the storefront's checkout, reach the panel through an event of your own, and a panel without a Reverb server keeps its lists current by polling.

## Refresh a list at once

By default a list collects the changes that arrive while it's open behind a **3 updated · Refresh** pill, so no row moves while the user selects or reads. Opt into immediate reloads with the table's `AutoRefresh`:

::include[../../../go/examples/shop/docs/realtime/live-data/refresh/orders.go#realtime/live-data/1]{meta='title="admin/orders.go"'}

Each reload runs the list's current query again, with its search, filters, sort and page, and each response applies the recipient's scope and visible columns. The list's records, record actions, versions, groups, summaries and tab counts reload together, at most once every two seconds, so a long import doesn't reload the list for each event.

## Follow your own event

The panel broadcasts its own writes. A write that your application makes outside the panel, such as an order that the storefront's checkout saves, reaches an open list through a broadcast event of yours. Give the event a private channel:

::include[../../../go/examples/shop/docs/realtime/live-data/events/order_placed.go#realtime/live-data/2]{meta='title="events/order_placed.go"'}

Dispatch it where the checkout saves the order, with `event.Dispatch(ctx, events.OrderPlaced{OrderID: order.ID})`, as [Laravel Go's broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#broadcasting-events) describes. Then have the table follow it with `LiveOnChannel`, naming the event's type and the channel without its `private-` prefix:

::include[../../../go/examples/shop/docs/realtime/live-data/storefront/orders.go#realtime/live-data/3]{meta='title="admin/orders.go"'}

The list takes the event as it takes the panel's own writes: behind the refresh pill, which counts each event as one change, since the event names no record the list could match, or at once with `AutoRefresh`. The resource's navigation badge and the widgets that follow its records reload on the event too. The list listens under the event's broadcast name, its `BroadcastAs` or else its type's name, as `broadcast.EventName` gives it. Call `LiveOnChannel` once for each event the list follows.

You don't authorize the channel yourself. The panel's broadcasting endpoint lets a user subscribe when the policy of a resource whose list follows the channel lets them `ViewAny`. Every subscriber receives the same payload, so give the event IDs alone: the list reloads its rows from the server, and the payload is never permission to read a record.

### Events under tenants

In a panel with tenants, each tenant's lists hear their own tenant's events alone. Put `{tenant}` in the channel, and the panel fills it with the list's tenant's segment in the panel's URLs, such as `acme` in `/admin/acme/orders`. The table follows `"orders.{tenant}"`, and the event's `BroadcastOn` returns `broadcast.Private("orders." + e.Store)` from a field that holds the same segment. The panel authorizes the channel at the tenant's endpoint, `POST {path}/{tenant}/broadcasting/auth`, for a member of that tenant, and refuses another tenant's channel there.

### Channels the panel refuses

The panel's `Register` refuses a list that follows a channel it can't listen on, so the application doesn't start. Each problem names the resource and the channel:

```text
halogen: the admin panel's orders resource's list follows the channel `halogen.orders`, which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`
halogen: the admin panel's orders resource's list follows the channel `orders.{order}`, whose `{order}` the list can't fill: name it with fixed segments and `{tenant}`
halogen: the admin panel's orders resource's list follows the channel `orders/placed`, which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots
halogen: the admin panel's orders resource's list follows the channel `orders`, which every tenant's lists would share: add the tenant's segment, as `orders.{tenant}`
halogen: the admin panel's orders resource's list follows the channel `orders.{tenant}`, whose `{tenant}` a panel without tenants has none of: drop it
halogen: the admin panel's orders resource's list follows the channel `orders.{tenant}.{tenant}`, which holds `{tenant}` twice: keep one
```

## Poll data that changes outside the panel

Polling reloads a list on a timer, for a panel that no Reverb server reaches:

::include[../../../go/examples/shop/docs/realtime/live-data/admin/products.go#realtime/live-data/5]{meta='title="admin/products.go"'}

`PollingToggle` lets the user pause the updates, and the browser keeps the pause for them. A toggle on a table without `Poll` stops the boot, since it would toggle nothing. Each poll costs a request and the list's query, so choose an interval that fits how fast the data changes and what its query costs.

A list keeps one way of staying current. In a panel that broadcasts to a configured Reverb server, the list reloads on its channels and sends neither its interval nor its toggle, so it never polls as well. The same table polls in a panel without that connection, such as a deploy that runs no Reverb server. A write that broadcasts nothing, such as a script that updates the stock in the database, reaches a live list through [an event of your own](#follow-your-own-event).

## Follow a widget's sources

Name the models whose writes change a widget with its `Live`:

::include[../../../go/examples/shop/docs/realtime/live-data/admin/dashboard.go#realtime/live-data/6]{meta='title="admin/dashboard.go"'}

`Live[models.Order]()` reloads the widget on each write of an order, and on each event that the orders list follows, for a user whom the orders resource lets `ViewAny`. Halogen doesn't infer the models from the widget's query. A [table widget](../../widgets/table-widgets.md) follows its resource with no declaration. A live widget, as a live list does, reloads on its channels rather than on its poll interval, which it keeps for a panel without a broadcast connection.

## Keep navigation counts current

Build the badge from the user's scoped query:

::include[../../../go/examples/shop/docs/realtime/live-data/badge/orders.go#realtime/live-data/7]{meta='title="admin/orders.go"'}

Every write of a resource that has a badge tells the panel's navigation channel, and the sidebar's badges reload together on it and on the events that their resources' lists follow. A page authorizes that channel once, however many badges it shows, and each reload counts every badge again under the user's access, at most once every two seconds. [Know the channels](set-up.md#know-the-channels) says what that channel tells someone who can't list orders.

Count within the same boundary as the list the badge leads to: `ScopedQuery` starts from the records that the list shows the user, and an unscoped count reveals how many records the user can't see.

The badges of a cluster's sub-navigation reload the same way: on the pages of a cluster, each member resource's badge reloads as its records change, for a user whom the resource lets `ViewAny`. Each badge loads after its page shows, so counting never holds up a visit.

## Keep open records current

An edit form follows its record's channel whatever the list's settings. Fields the user left alone take the saved values, fields the user edited keep their input, and a field that both changed waits for the user's review. The resource's version check still refuses a save over a newer record, as [Keep drafts and autosave](../forms/drafts-and-autosave.md#handle-a-conflict) describes. A deletion shows the form that the record is gone rather than reloading it.

## See also

- How-to: [Set up broadcasting](set-up.md)
- Reference: [Stats widgets](../../widgets/stats.md)
- How-to: [Add tabs to a list](../../tables/saved-views.md#tabs)
- Reference: [Broadcast wire data](../../shared/broadcasts.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
