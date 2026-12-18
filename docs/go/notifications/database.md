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

Database notifications retain messages across visits so the user can return to an alert or a completed export.

A stored message carries the same content as a toast: a title, a status, and an optional body, icon and actions. [Package halogen's documentation](https://pkg.go.dev/halogenhq.dev/halogen#Notification) lists every setter of `halogen.Notification`.

## Register the store

Create the table's migration:

```sh
laravel make:migration create_notifications_table
```

Give it the columns that package `databasenotifications` reads and writes:

::include[../../../go/examples/shop/database/migrations/migrations.go#notifications/database/2]{meta='title="database/migrations/2026_12_10_012000_create_notifications_table.go"'}

`id` is a ULID, `user_id` the user's key, `data` the notification as JSON, `read_at` null while the message is unread, and `created_at` the moment it was stored. The two indexes serve the bell's pages, newest first, and its unread count. The foreign key removes a user's messages with the user. Run the migration:

```sh
laravel migrate
```

The table is the whole store: Go needs no model for it. `databasenotifications.New` names the table, and the panel's `DatabaseNotifications` shows what it keeps:

::include[../../../go/examples/shop/docs/notifications/database/admin/panel.go#notifications/database/3]{meta='title="admin/panel.go"'}

The panel registers the store, which adds the notification channel `halogen.database`. The channel stores a message for each user it's sent to, under the user's `AuthIdentifier()`. Each panel that shows the messages takes the same value, and the application refuses to start when two panels name different tables. To store notifications in an application whose panels show no bell, list the value in `Packages` in `bootstrap/app.go`.

The bell shows the signed-in user's unread count. Read, delete and mark operations are restricted to that user; another user's notification returns `404`. Messages belong to a user across tenants, so include the correct tenant in resource URLs.

## Send a notification to a user

Call `SendToDatabase` to store the content immediately. This helper links an admin to the product that needs restocking:

::include[../../../go/examples/shop/docs/notifications/database/admin/stock.go#notifications/database/4]{meta='title="admin/stock.go"'}

`EditURL` builds the product's URL in the panel of the request that `ctx` carries, under its tenant, so call the helper while the panel serves a request, such as in an action's `Handle`. Outside one, as in a queued job, it fails with `halogen: a URL of the panel is in the panel of the request it serves, and the context carries none`: build the URL during the request and pass it to the job.

The stored title, body, icon and action have this appearance when drawn as a toast:

::include[../../../go/examples/shop/docs/notifications/database/admin/stock.go#notifications/database/5]{meta='title="admin/stock.go"'}

The drawer uses the same content. **Restock** marks the stored message read before opening the product. Opening that product still checks the resource policy and scope.

A title, body or action label from a [catalog](../panels/languages.md#label-your-own-fields-from-a-catalog) reads in the recipient's language, whoever sends it. `SendToDatabase` and `Broadcast` word it in the locale that the panel's `PreferredLocaleFunc` gives the user, as Laravel's `HasLocalePreference` does, or else in the locale of `ctx`. `QueueToDatabase` queues it for each user in theirs, and stores it once the transaction commits. A notification that `notification.Queue` queues reads in English, since its `Messages` takes no context to find the panel's locale in.

## Queue delivery to several users

Use Laravel for Go's `notification.Queue` to queue a message for several recipients:

::include[../../../go/examples/shop/docs/notifications/database/admin/sold_out.go#notifications/database/6]{meta='title="admin/sold_out.go"'}

A `*halogen.Notification` is a `notification.Notification[any]`, whose message goes to the database channel alone, so its recipients are `any` values. `notification.QueueAll` and `notification.SendAll` take a slice of models only for a notification over pointers to that model, which Halogen's isn't, so the helper collects a pointer to each admin. Each recipient must be an `auth.Authenticatable`: the channel panics on any other type.

The message uses the danger status:

::include[../../../go/examples/shop/docs/notifications/database/admin/sold_out.go#notifications/database/7]{meta='title="admin/sold_out.go"'}

Queued delivery waits for the database transaction to commit; rollback discards it. Run a [queue worker](https://laravel.com/go/docs/0.x/queues#running-the-worker) for queued jobs. The channel validates action URLs before a message is stored or queued. `SendToDatabase` returns the store's error, and a queued delivery retries its job when the store fails.

An application notification can store Halogen's message beside its other channels. Its `Messages` method returns the message that Halogen's notification builds for the recipient:

::include[../../../go/examples/shop/docs/notifications/database/notifications/order_cancelled.go#notifications/database/8]{meta='title="notifications/order_cancelled.go"'}

`OrderCancelled` takes a `*models.User`, so `notification.Queue(ctx, notifications.OrderCancelled{Order: order}, &user)` sends it to one member, and `notification.QueueAll` to a query's slice of users. To email the member too, set the `Mail` of the returned `notification.Messages`. For order #10263, that method produces:

::include[../../../go/examples/shop/docs/notifications/database/notifications/order_cancelled.go#notifications/database/9]{meta='title="notifications/order_cancelled.go"'}

[Laravel for Go's notifications](https://laravel.com/go/docs/0.x/notifications) describes dispatch and channel composition.

## Read and refresh messages

The bell opens the latest messages first and loads further batches of 20 as the user scrolls. Users can mark one message read or unread, remove it, mark all read or clear the list. Failed optimistic changes roll back and show an error toast.

The unread count loads on visits and polls every 30 seconds. Change the interval on the panel:

::include[../../../go/examples/shop/docs/notifications/database/polling/panel.go#notifications/database/10]{meta='title="admin/panel.go"'}

Polling waits during writes. A count increase announces the change and reloads the open drawer. `WithoutDatabaseNotificationsPolling()` disables the timer. An interval below one millisecond fails the boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's database notifications can't poll more often than every millisecond: give DatabaseNotificationsPollingInterval a longer interval
```

[Broadcast delivery](broadcast.md) can refresh the count without that timer.

## Place the bell

Move the bell from the header to the sidebar:

::include[../../../go/examples/shop/docs/notifications/database/bell/panel.go#notifications/database/11]{meta='title="admin/panel.go"'}

A collapsed sidebar retains an accessible icon and count. Top navigation and panels without navigation place it in the header. A panel without a topbar places it in the sidebar.

A custom component can request the drawer through the core package's public `openDatabaseNotifications` function. See the [JavaScript core reference](../../shared/javascript-core.md) for the client API; it has no effect without database notifications.

## Prune read messages

Choose a retention policy explicitly. This daily task removes messages read more than 90 days ago and retains unread messages:

::include[../../../go/examples/shop/docs/notifications/database/commands/schedule.go#notifications/database/12]{meta='title="commands/schedule.go"'}

An unread message's `read_at` is null, which no comparison matches, so the task never removes it. Pass `commands.Schedule` as the application's `Options.Schedule` in `bootstrap/app.go`, and run the scheduler as [Laravel for Go's scheduling](https://laravel.com/go/docs/0.x/scheduling#running-the-scheduler) describes. Consider the retained unread messages when sizing storage; reading and deleting are different operations.

## Test recipients and content

Use `notificationtest.New` to intercept delivery without storing messages. `halogentest.AssertDatabaseNotificationSent` checks the database channel:

::include[../../../go/examples/shop/docs/notifications/database/tests/stock_test.go#notifications/database/13]{meta='title="tests/stock_test.go"'}

The test requires delivery to an admin and rejects delivery to staff. The type argument names the notification: `*halogen.Notification` for one that `SendToDatabase` or `notification.Queue` sends, or the application's own type, such as `notifications.OrderCancelled`. The fake builds and validates each message as a real send does, and counts a queued message as sent. [Laravel for Go's notification fake](https://laravel.com/go/docs/0.x/notifications#testing) has the assertions for the other channels.

## Troubleshooting

A missing bell can mean the unread-count query failed. The panel reports the error to the log and hides the bell; a missing table is the usual cause, which `laravel migrate` fixes. A queued message needs a committed transaction and a worker. An unsafe action URL fails the send, immediate or queued, before anything is stored. A send that panics with `notification: no channel sends databasenotifications.Message` comes from an application where no panel takes a `databasenotifications` store.

## See also

- How-to: [Broadcast a notification](broadcast.md)
- Reference: [HTTP routes and endpoint behavior](../../shared/routes.md)
- Reference: [@halogenhq/core](../../shared/javascript-core.md)
