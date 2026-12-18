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

Keep alerts and download links behind the bell, where users find them again on a later visit. [Database delivery](index.md) is for a message that must outlast its request.

## Register the store

Generate the model and run its migration.

```sh
laravel halogen:install --notifications
laravel migrate
```

The generated `DatabaseNotification` keeps the serialized message, its recipient, when it was created and when it was read. It derives `halogen::DatabaseNotificationStore` after its `#[model(..)]`. The derive implements `halogen::store::DatabaseNotificationStore` with queries that each filter by the user's key, and makes `crate::models::User` a recipient of `halogen::Database`. When the panel's users are another model, name it with `#[database_notification(user = Member)]`.

::include[../../../rust/examples/shop/src/models/database_notification.rs#notifications/database/2]{meta='title="src/models/database_notification.rs"'}

`user_id` holds the user's key type, and its foreign key deletes a user's messages with the user. Register the model with each panel that shows the bell. A notification is stored in one model, so the application refuses to boot when two panels name different ones.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/3]{meta='title="src/admin/mod.rs"'}

The bell counts the signed-in user's unread messages, and reading or changing another user's notification answers `404`. A user's messages follow them across tenants, so build each link in the tenant it means.

## Send a notification to a user

When stock falls to five units or fewer, `tell_low_stock` takes the admin and the product, builds the Edit URL from the product's slug and calls `send_to_database` at once.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/4]{meta='title="src/admin/stock.rs"'}

The drawer shows the same title, body and action as this toast.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/5]{meta='preview="The database notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

**Restock** marks the message read before it opens the Edit page, where the resource still checks the user's scope and policy.

A title, body or action label from a [catalog](../panels/languages.md#label-your-own-fields-from-a-catalog) reads in the recipient's language, whoever sends it. `send_to_database` and `broadcast` word it in the locale that the panel's `preferred_locale_with` gives the user, as Laravel's `HasLocalePreference` does, or else in the locale of the current request or job. `queue_to_database` queues it for each user in theirs, and stores it once the transaction commits. A notification that `laravel::notification::to` queues reads in the locale of the request that queues it.

## Queue delivery to several users

For a sold-out product, select the admins and pass them to `laravel::notification::to`, which queues one message for them.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/6]{meta='title="src/admin/stock.rs"'}

For Pulse Sport Earbuds the helper builds this danger message.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/7]{meta='preview="The database notification shown as a danger toast titled Pulse Sport Earbuds sold out."'}

A queued delivery waits for the transaction's commit, and a rollback discards it. A [queue worker](../deployment/workers.md) runs the committed jobs. The channel checks the action URLs before it stores a message, and passes on the store's errors.

To deliver to the database beside other channels, return a `halogen::Notification` from a method marked `#[via(halogen::Database)]`. This `OrderCancelled` notification reads the number from its order.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/8]{meta='title="src/notifications/order_cancelled.rs"'}

For order 10263 the database method gives this content.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/9]{meta='preview="The database notification shown as a danger toast titled Order #10263 was cancelled."'}

## Read and refresh messages

The bell opens on the latest messages, and scrolling loads them 20 at a time. Users mark a message read or unread, delete it, mark them all read or clear the list. A change that fails rolls back and says so.

The count loads on each visit and polls every 30 seconds. `Duration::from_secs(60)` polls once a minute.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/10]{meta='title="src/admin/mod.rs"'}

Polling waits while a write runs. A higher count announces itself and refreshes an open drawer. An interval under a millisecond fails the boot, and `without_database_notifications_polling()` turns the timer off, while [broadcasts](broadcast.md) still refresh the count.

## Place the bell

The bell sits in the header, and `DatabaseNotificationsPosition::Sidebar` moves it to the sidebar.

::include[../../../rust/examples/shop/docs/notifications/src/database.rs#notifications/database/11]{meta='title="src/admin/mod.rs"'}

A collapsed sidebar keeps the icon and the count within reach. Top navigation and layouts without navigation keep the bell in the header, and a layout without a top bar puts it in the sidebar.

A custom component opens the drawer with [`openDatabaseNotifications`](../../shared/javascript-core.md), which does nothing without database delivery.

## Prune read messages

Schedule `prune_notifications` daily to delete the messages read more than 90 days ago.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/12]{meta='title="src/console/mod.rs"'}

The cutoff reads `read_at`, so an unread message stays however old it is.

## Test recipients and content

Install `notification::fake()` before calling the queued helper. The test defines `tell_sold_out`, creates both roles and checks the database channel without writing messages.

::include[../../../rust/examples/shop/docs/notifications/tests/samples/database.rs#notifications/database/13]{meta='title="tests/stock.rs"'}

The admin's assertion checks the title's ending, and the second rules out a delivery to staff.

## Troubleshooting

When the bell stays empty, check the unread query in the log and run [the doctor](../deployment/doctor.md), which checks the table. When a queued message never arrives, check that its transaction committed and that a worker runs. An unsafe action URL stops either delivery.

## See also

- How-to: [Broadcast a notification](broadcast.md)
- Reference: [Notification options](reference.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
