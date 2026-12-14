---
title: Broadcast a notification
description: Deliver a toast to a user’s connected panel pages and refresh their unread notification count.
type: how-to
related:
  - notifications/database
  - notifications/reference
  - realtime/set-up
  - testing/events-and-notifications
prerequisites:
  - notifications
  - realtime
filament: Broadcast notifications
---

Show a stock warning while an admin has the panel open. If they also need it after signing back in, [store the message](database.md) before broadcasting. Set up [broadcasting](../realtime/set-up.md) and a queue worker first.

## Enable reception on the panel

Enable database notifications and broadcasting on each panel that should receive live messages.

::include[../../../rust/examples/shop/docs/notifications/src/broadcast.rs#notifications/broadcast/1]{meta='title="src/admin/mod.rs"'}

The unread count subscribes the page to `halogen-user.{key}`. The panel middleware protects the channel authorization route, such as `POST /admin/broadcasting/auth`. Only the matching user can subscribe.

## Send durable and live feedback

Call `tell_low_stock` when stock reaches five units or fewer. It builds a link from the product slug, stores a clone for the admin and broadcasts the original through the default connection and queue.

::include[../../../rust/examples/shop/docs/notifications/src/broadcast.rs#notifications/broadcast/2]{meta='title="src/admin/stock.rs"'}

For Pulse Sport Earbuds with five units left, the connected page shows this warning.

::include[../../../rust/examples/shop/docs/notifications/src/broadcast.rs#notifications/broadcast/3]{meta='preview="The broadcast notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

A live event refreshes the unread count once any pending write finishes. Storing first lets the refresh include this message. If the broadcast fails, the stored copy remains.

Each connected panel receives the event. A closed page misses the toast. **Restock** still requires access to the product.

## Address several recipients

`Notification::broadcast` takes one recipient. In `announce_sold_out`, query users with `Role::Admin` and send a clone to each private channel.

::include[../../../rust/examples/shop/docs/notifications/src/broadcast.rs#notifications/broadcast/4]{meta='title="src/admin/stock.rs"'}

The sold-out message uses the product name as part of the title and sets `Status::Danger`.

::include[../../../rust/examples/shop/docs/notifications/src/broadcast.rs#notifications/broadcast/5]{meta='preview="The broadcast notification shown as a danger toast titled Pulse Sport Earbuds sold out."'}

Staff receive nothing from this loop. Unlike the low-stock helper, it leaves no message in the bell.

## Handle delivery failures

Halogen checks action URLs before dispatch. Use relative paths or the `http`, `https`, `mailto` or `tel` scheme. An unsafe URL, missing connection or queue failure returns an error.

With `BROADCAST_CONNECTION=log`, the worker logs the event. Browser delivery needs a [Reverb connection](../deployment/realtime.md). Stored messages still appear on later visits or polls.

## Test the recipient

Use `broadcast::fake()` to check dispatch without Reverb. This test file defines the announcement helper and calls it with a factory product. The assertion matches both admin and title.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/broadcast.rs#notifications/broadcast/6]{meta='title="tests/stock.rs"'}

Also check that a staff user stays outside the audience. Test database delivery separately when using both channels.

## Troubleshooting

For a missing toast, check the panel registrations, worker and browser connection at delivery time. If `broadcast` returns an error, inspect the reported URL, connection or queue before retrying.

## See also

- How-to: [Keep database notifications](database.md)
- Reference: [Notification options](reference.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
