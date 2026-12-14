---
title: Keep database notifications
description: Store messages behind the notification bell, deliver them immediately or through a queue, and prune read messages.
type: how-to
related:
  - notifications/reference
  - notifications/broadcast
  - testing/events-and-notifications
  - deployment/doctor
prerequisites:
  - notifications
filament: Database notifications
---

Keep alerts and download links behind the bell so users can return to them on a later visit. Choose [database delivery](index.md) when a message must outlast the request.

## Register the store

Generate the storage model and run its migration.

```sh
laravel halogen:install --notifications
laravel migrate
```

The generated `DatabaseNotification` stores the serialized message, recipient, creation time and optional read time. The attribute implements the store and makes `User` a recipient of `halogen::Database`.

::include[../../../rust/examples/shop/src/models/database_notification.rs#notifications/database/2]{meta='title="src/models/database_notification.rs"'}

Match `user_id` to the user's key type. The generated foreign key removes messages when the user is deleted. Register the storage model with the panel.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/3]{meta='title="src/admin/mod.rs"'}

The bell counts unread messages for the signed-in user. Reading or changing another user's notification returns `404`. Messages follow the user across tenants, so build links with the intended tenant context.

## Send a notification to a user

When stock falls to five units or fewer, call `tell_low_stock` with the admin and product. It builds the Edit URL from the slug and calls `send_to_database` immediately.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/4]{meta='title="src/admin/stock.rs"'}

The drawer uses the same title, body and action as this toast example.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/5]{meta='preview="The database notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

**Restock** marks the message read before opening Edit. The resource still checks the user's scope and policy.

## Queue delivery to several users

For a sold-out product, select the admins and pass their slice to `laravel::notification::to`. Queue one message for that audience.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/6]{meta='title="src/admin/stock.rs"'}

For Pulse Sport Earbuds the helper builds this danger message.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/7]{meta='preview="The database notification shown as a danger toast titled Pulse Sport Earbuds sold out."'}

Queued delivery waits for commit. A rollback discards it. Run a [queue worker](../deployment/workers.md) to process committed jobs. The channel checks action URLs before storage and propagates storage errors.

To use database delivery alongside other channels, return `halogen::Notification` from a method marked `#[via(halogen::Database)]`. This `OrderCancelled` notification reads the number from its order.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/8]{meta='title="src/notifications/order_cancelled.rs"'}

For order 10263 the database method produces this content.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/9]{meta='preview="The database notification shown as a danger toast titled Order #10263 was cancelled."'}

## Read and refresh messages

Open the bell to see the latest messages first. Scrolling loads batches of 20. Users can mark individual messages read or unread, delete them, mark all read or clear the list. A failed optimistic change rolls back and shows an error.

The count loads on visits and polls every 30 seconds. Set the interval to one minute with `Duration::from_secs(60)`.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/10]{meta='title="src/admin/mod.rs"'}

Polling waits during writes. An increase announces the change and refreshes an open drawer. An interval below one millisecond fails boot. Use `without_database_notifications_polling()` to disable the timer. [Broadcasts](broadcast.md) can still refresh the count.

## Place the bell

The bell defaults to the header. Choose `DatabaseNotificationsPosition::Sidebar` to place it in the sidebar.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/11]{meta='title="src/admin/mod.rs"'}

A collapsed sidebar keeps the icon and count accessible. Top navigation and layouts without navigation use the header. Without a top bar, the bell goes in the sidebar.

A custom component can call [`openDatabaseNotifications`](../../shared/javascript-core.md) to open the drawer. It has no effect without database delivery.

## Prune read messages

Schedule `prune_notifications` daily to delete messages read more than 90 days ago.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/12]{meta='title="src/console/mod.rs"'}

The cutoff applies to `read_at`. Unread messages remain even when their creation date falls outside the retention period.

## Test recipients and content

Install `notification::fake()` before calling the queued helper. The test defines `tell_sold_out`, creates both roles and checks the database channel without writing messages.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/13]{meta='title="tests/stock.rs"'}

The admin assertion checks the title's ending. The second assertion rules out delivery to staff.

## Troubleshooting

For a missing bell, check the unread query in the log and run [the doctor](../deployment/doctor.md) to check the table. For a missing queued message, check commit and worker status. An unsafe action URL blocks either delivery path.

## See also

- How-to: [Broadcast a notification](broadcast.md)
- Reference: [Notification options](reference.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
