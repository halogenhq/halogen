---
title: Notifications
description: Show a message after an action, keep messages for a user and reach the tabs they have open.
---

## Introduction

A notification is a short message for the user. You create one with a title:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-1]{meta='title="src/notifications/saved.rs" preview="An info toast titled Saved."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/saved.go#panels/notifications/reference-1]{meta='title="notifications/saved.go"'}

::include[../../php/examples/shop/docs/panels/saved.php#panels/notifications/reference-1]

There are three ways to deliver it:

- **As a toast**, for the person whose click caused it. It appears in a corner and goes away by itself.
- **To the bell**, for a message the user should find later. It stays in your database until they remove it.
- **To open tabs**, for something that just happened. The user sees a toast in every tab they have open.

You may change [how the message looks](#options) in the same way for all three.

## Showing a toast [#toasts]

### After an action

Most toasts come from an [action](../actions/index.md). Return one with :rust[`ActionResult::success`]:go[`action.Success`]:php[`ActionResult::success`], or with :rust[`ActionResult::danger`]:go[`action.Danger`]:php[`ActionResult::danger`] if something went wrong:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/mark_as_shipped.go#panels/notifications/toasts-1]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/Notifications/MarkAsShipped.php#panels/notifications/toasts-1]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

If you need more than a title, pass a whole notification to :rust[`ActionResult::notify`]:go[`action.Notify`]:php[`ActionResult::notify`].

### From other code

In a hook or a handler, use the :rust[`send`]:go[`Send`]:php[`send`] method. In this example, someone saves a product that has no stock left:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/products.go#panels/notifications/toasts-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Notifications/ProductResource.php#panels/notifications/toasts-2]{meta='title="app/Admin/ProductResource.php"'}

You may send several during one request. They appear on the next page, in the order you sent them.

Outside a request of the panel, such as in a queued job, there is no page to show it on, so :rust[`send`]:go[`Send`]:php[`send`] does nothing. Use the bell or a broadcast there.

If a save fails, the user sees a toast without any work of yours. You may [change its text](index.md#errors). Validation errors appear on the fields instead.

### Moving the toasts

By default, toasts appear at the bottom of the page, at the end of the line: on the right in English, and on the left in Arabic. You may move them using :rust[`notifications_position`]:go[`NotificationsPosition`]:php[`notificationsPosition`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/panel.go#panels/notifications/toasts-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Snippets.php#panels/notifications/toasts-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

Choose the top or the bottom, and the start, the center or the end.

## Designing a notification [#options]

### Status

The status gives a notification its icon and color. By default it is an info message, and you may change that using :rust[`status`]:go[`Status`]:php[`status`]. Use success for something that worked:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-2]{meta='preview="A success toast titled Order #10263 shipped."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipped.go#panels/notifications/reference-2]{meta='title="notifications/shipped.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-2]

Use warning for something that needs attention soon:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-3]{meta='preview="A warning toast titled Pulse Sport Earbuds is out of stock."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/out_of_stock.go#panels/notifications/reference-3]{meta='title="notifications/out_of_stock.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-3]

And danger for something that failed:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-4]{meta='preview="A danger toast titled Order #10263 could not be shipped."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipping_failed.go#panels/notifications/reference-4]{meta='title="notifications/shipping_failed.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-4]

### Body

You may add more text below the title using :rust[`body`]:go[`Body`]:php[`body`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-5]{meta='preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/stock.go#panels/notifications/reference-5]{meta='title="notifications/stock.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-5]

If part of the text should stand out, use :rust[`markdown_body`]:go[`MarkdownBody`]:php[a `Markdown`] instead. Halogen turns the Markdown into HTML on the server and removes anything unsafe, so you may include text that users wrote. In this example, the :rust[`color`]:go[`Color`]:php[`color`] method also gives the toast a colored background:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-6]{meta='preview="An info-tinted Gift order toast with order number #10263 in bold in its body."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/gift.go#panels/notifications/reference-6]{meta='title="notifications/gift.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-6]

### Icon

You may replace the icon of the status using :rust[`icon`]:go[`Icon`]:php[`icon`], and its color using :rust[`icon_color`]:go[`IconColor`]:php[`iconColor`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-8]{meta='preview="An Order #10263 shipped toast with a truck icon in the primary color."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipping_colored.go#panels/notifications/reference-8]{meta='title="notifications/shipping_colored.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-8]

### Duration

By default, a toast closes by itself after five seconds. A danger one stays until the user closes it, since it often says that something wasn't saved. To choose the time yourself, use the :rust[`duration`]:go[`Duration`]:php[`duration`] method:php[, in seconds]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-13]{meta='title="src/notifications/saved.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/saved_for_ten_seconds.go#panels/notifications/reference-13]{meta='title="notifications/saved_for_ten_seconds.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-13]

If the user must not miss a toast of another status, you may keep it open until they close it using :rust[`persistent`]:go[`Persistent`]:php[`persistent`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-12]{meta='preview="A success toast titled Price list ready with a Download link and a close button."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/price_list.go#panels/notifications/reference-12]{meta='title="notifications/price_list.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-12]

### Links and buttons

You may add actions below the message using :rust[`actions`]:go[`Actions`]:php[`actions`]. Each one has a label. It may open an address with :rust[`url`]:go[`URL`]:php[`url`], close the toast with :rust[`close`]:go[`Close`]:php[`close`] or [run an action](#running-an-action-from-a-notification):

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-9]{meta='preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/order.go#panels/notifications/reference-9]{meta='title="notifications/order.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/reference-9]

An address may be a path of your application, or start with `https`, `http`, `mailto` or `tel`. Halogen refuses anything else.

By default, an action is a link. You may make it a :rust[`button`]:go[`Button`]:php[`button`] or an :rust[`icon_button`]:go[`IconButton`]:php[`iconButton`], and turn it back using :rust[`link`]:go[`Link`]:php[`link`].:rust[ To change its text later, use `label`.]:go[ To change its text later, use `Label`.] You may also set its :rust[`icon`]:go[`Icon`]:php[`icon`] and :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`], and open the address in another tab with :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/action-looks]{meta='preview="A toast titled Order #10263 was cancelled with a Refund button and a printer icon in the primary color."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/action_looks.go#panels/notifications/action-looks]{meta='title="notifications/cancelled.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/action-looks]

The :rust[`color`]:go[`Color`]:php[`color`] method changes a link or an icon button. A button keeps its neutral color. An icon button still needs a label, because people who use a screen reader hear it.

### Running an action from a notification

A button may also run an [action](../actions/index.md) of a resource on a record, using :rust[`run`]:go[`RunURL`]:php[`runUrl`, which takes the address that the resource's own `runUrl` gives]. The action must be one of the resource's record actions. In this example, the user ships the order without opening it:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-10]{meta='title="src/admin/orders.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/reference/admin/orders.go#panels/notifications/reference-10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Messages.php#panels/notifications/reference-10]

Halogen checks that the user may run the action when they press the button, and shows its result. The action's rate limit applies too. The first message stays open unless you add :rust[`close`]:go[`Close`]:php[`close`].

It runs at once, without a confirmation or a form, so only use it for actions that need neither. An action that [requires a version](../actions/results-and-undo.md#requiring-the-version-the-user-saw) doesn't work here either, because a message doesn't say which version the user saw. :rust[`run` returns an error for it.]:go[`RunURL` returns an error for it, and for an action with a form.]:php[`runUrl` throws an exception for it, and for an action with a form.]

## Keeping notifications in the bell [#database]

A bell in the top bar shows how many messages the user hasn't read. It opens a list where they can read, mark and remove them. The list loads 20 messages at a time, the latest first.

The messages are in your database. To create the table, run this command:

:::rust
```bash
laravel halogen:install --notifications
```

It writes a model and a migration:
:::

:::go
```bash
laravel make:migration create_notifications_table
```

Fill in the migration as follows. The `read_at` column stays empty until the user has read the message:
:::

:::php
```sh
php artisan make:notifications-table
```

It writes a migration. If you don't have a panel yet, `php artisan halogen:install --notifications` writes one with a bell and the migration.

If the keys of your users are UUIDs, write `uuidMorphs` in place of `morphs` in the migration, and `ulidMorphs` for ULIDs. Otherwise PostgreSQL refuses the messages.
:::

::include[../../rust/examples/shop/src/models/database_notification.rs#panels/notifications/database-2]{meta='title="src/models/database_notification.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#panels/notifications/database-2]{meta='title="database/migrations/2026_12_10_012000_create_notifications_table.go"'}

Run :rust[`laravel migrate`]:go[`laravel migrate`]:php[`php artisan migrate`], then add the bell to the panel using :rust[`database_notifications`]:go[`DatabaseNotifications`]:php[`databaseNotifications`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/panel.go#panels/notifications/database-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Snippets.php#panels/notifications/database-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen uses the bell too. :rust[It tells users when an import, a [queued export](../resources/exporting.md), an Excel export or a queued action is done, and when a colleague [mentions them](collaboration.md#discussions).]:go[It tells users when an import, a [queued export](../resources/exporting.md), an Excel export or a queued action is done, and when a colleague [mentions them](collaboration.md#discussions).]:php[It tells users when an [import](../resources/importing.md), a [queued export](../resources/exporting.md) or a [queued action](../actions/queued-actions.md) is done, and when a colleague [mentions them](collaboration.md#discussions).] A panel with one of these features needs the bell:rust[, and doesn't start without it]:go[, and doesn't start without it]:php[. Without it, the panel shows an error while `APP_DEBUG` is on].

:::go
A store holds the messages of one type of user. If a panel with another type shares the store, that panel has no bell and stores no messages.
:::

### Sending to a user

You may store the notification for one user at once using the :rust[`send_to_database`]:go[`SendToDatabase`]:php[`sendToDatabase`] method:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-4]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/stock.go#panels/notifications/database-4]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/notifications/StockAlerts.php#panels/notifications/database-4]{meta='title="app/Notifications/StockAlerts.php"'}

This is how it looks:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-5]{meta='preview="A warning toast titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/stock.go#panels/notifications/database-5]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/database-5]

The link here also calls :rust[`mark_as_read`]:go[`MarkAsRead`]:php[`markAsRead`], so the message counts as read once the user follows it. For the opposite, use :rust[`mark_as_unread`]:go[`MarkAsUnread`]:php[`markAsUnread`]. In this example, **Later** closes the toast, and the message still counts as unread in the bell:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/mark-actions]{meta='title="src/notifications/review.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/action_looks.go#panels/notifications/mark-actions]{meta='title="notifications/review.go"'}

::include[../../php/examples/shop/docs/panels/notifications.php#panels/notifications/mark-actions]

### Sending to many users

If you write to a whole team, you may let the queue do the work using :rust[`queue_to_database`]:go[`QueueToDatabase`]:php[`queueToDatabase`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/queue-to-database]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/queued.go#panels/notifications/queue-to-database]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/notifications/StockAlerts.php#panels/notifications/queue-to-database]{meta='title="app/Notifications/StockAlerts.php"'}

You need a running [queue worker](../production/queues-and-files.md). If you call it inside a database transaction, the messages go out once the transaction is saved.

:::rust
Each user may read the message in their own language. [Translate its text](languages.md#translating-your-own-texts) as you do any other, and tell the panel [which language each user prefers](languages.md#notifications).
:::

:::go
Each user may read the message in their own language. [Translate its text](languages.md#translating-your-own-texts) as you do any other, and tell the panel [which language each user prefers](languages.md#notifications).
:::

:::php
Each user may read the message in their own language. Pass the title and the body as closures that call `__()`, and implement Laravel's `HasLocalePreference` on your `User` model. Halogen runs the closures once for each user, in the language they prefer.
:::

### Using a Laravel notification

You may already have a Laravel notification that sends an email. To show it in the bell as well, :rust[add Halogen's database channel to it]:go[add Halogen's database channel to it]:php[send it over Laravel's `database` channel, with Halogen's type and a notification of Halogen's as its data]:

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-8]{meta='title="src/notifications/order_cancelled.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/notifications/order_cancelled.go#panels/notifications/database-8]{meta='title="notifications/order_cancelled.go"'}

::include[../../php/examples/shop/docs/notifications/OrderCancelled.php#panels/notifications/database-8]{meta='title="app/Notifications/OrderCancelled.php"'}

### Refreshing the count

By default, the bell asks the server for the number of unread messages every 30 seconds. You may change this using :rust[`database_notifications_polling_interval`]:go[`DatabaseNotificationsPollingInterval`]:php[`databaseNotificationsPollingInterval`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/polling/panel.go#panels/notifications/database-10]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Snippets.php#panels/notifications/database-10]{meta='title="app/Providers/AdminPanelProvider.php"'}

Every open tab asks, even if nobody looks at it. If your server sleeps when it has no requests, one forgotten tab keeps it awake. Choose a longer interval there, or none.

To ask only when the user opens another page, use :rust[`without_database_notifications_polling`]:go[`WithoutDatabaseNotificationsPolling`]:php[`withoutDatabaseNotificationsPolling`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/without-polling]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/bell/stopped.go#panels/notifications/without-polling]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Snippets.php#panels/notifications/without-polling]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Moving the bell

You may move the bell from the top bar to the sidebar, above the user menu, using :rust[`database_notifications_position`]:go[`DatabaseNotificationsPosition`]:php[`databaseNotificationsPosition`]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/bell/panel.go#panels/notifications/database-11]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Snippets.php#panels/notifications/database-11]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Removing old messages

The table grows over time. You may delete the messages that users have read with a scheduled task:

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-12]{meta='title="src/console/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/commands/schedule.go#panels/notifications/database-12]{meta='title="commands/schedule.go"'}

::include[../../php/examples/shop/docs/routes/console.php#panels/notifications/database-12]{meta='title="routes/console.php"'}

Messages that nobody has read stay, because the task looks at the date they were read.

### Testing

You may check who received a message without storing it:

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-13]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/tests/stock_test.go#panels/notifications/database-13]{meta='title="tests/stock_test.go"'}

::include[../../php/examples/shop/tests/Samples/SoldOutTest.php#panels/notifications/database-13]{meta='title="tests/Feature/SoldOutTest.php"'}

## Reaching open tabs [#broadcast]

A broadcast shows a toast in every tab where the user has the panel open, whichever page they are on. The panel must be [connected to a socket server](realtime.md#set-up):

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/panel.go#panels/notifications/broadcast-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Realtime/Snippets.php#panels/notifications/broadcast-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

A user who has closed the panel never sees a broadcast. If the message matters, store it first, then send it with :rust[`broadcast`]:go[`Broadcast`]:php[`broadcast`]. The bell's count is updated at the same moment:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-2]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/stock.go#panels/notifications/broadcast-2]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/notifications/LiveStock.php#panels/notifications/broadcast-2]{meta='title="app/Notifications/LiveStock.php"'}

If the broadcast fails, the stored message is still there.

Each broadcast goes to one user, on a channel that nobody else can read. To reach several, :rust[send it to each of them]:go[send it to each of them]:php[pass them all]:

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-4]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/sold_out.go#panels/notifications/broadcast-4]{meta='title="admin/sold_out.go"'}

::include[../../php/examples/shop/docs/notifications/LiveStock.php#panels/notifications/broadcast-4]{meta='title="app/Notifications/LiveStock.php"'}

You may test a broadcast like this:

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/broadcast-6]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/tests/stock_test.go#panels/notifications/broadcast-6]{meta='title="tests/stock_test.go"'}

::include[../../php/examples/shop/tests/Samples/LiveSoldOutTest.php#panels/notifications/broadcast-6]{meta='title="tests/Feature/LiveSoldOutTest.php"'}

## Available methods

These belong to a notification:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Title | `Notification::new` | `NewNotification` | `Notification::make` | Create a notification. |
| Status | `status` | `Status` | `status` | Set its meaning, which gives the icon and color. |
| Body | `body`, `markdown_body` | `Body`, `MarkdownBody` | `body` | Add plain text or Markdown. |
| Background | `color` | `Color` | `color` | Give it a colored background. |
| Icon | `icon`, `icon_color` | `Icon`, `IconColor` | `icon`, `iconColor` | Replace the icon or its color. |
| Time | `duration`, `persistent` | `Duration`, `Persistent` | `duration`, `persistent` | Close it after a time, or only when the user does. |
| Actions | `actions` | `Actions` | `actions` | Add links and buttons. |
| Toast | `send` | `Send` | `send` | Show it on the next page. |
| Bell | `send_to_database`, `queue_to_database` | `SendToDatabase`, `QueueToDatabase` | `sendToDatabase`, `queueToDatabase` | Store it at once or from the queue. |
| Open tabs | `broadcast` | `Broadcast` | `broadcast` | Show it in every open tab of a user. |

These belong to an action of a notification:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Label | `NotificationAction::new`, `label` | `NewNotificationAction`, `Label` | `NotificationAction::make` | Set the text. |
| Address | `url`, `open_url_in_new_tab` | `URL`, `OpenURLInNewTab` | `url`, `openUrlInNewTab` | Open a page. |
| Record action | `run` | `RunURL` | `runUrl` | Run an action of a resource. |
| Bell | `mark_as_read`, `mark_as_unread` | `MarkAsRead`, `MarkAsUnread` | `markAsRead`, `markAsUnread` | Change whether the message counts as read. |
| Closing | `close` | `Close` | `close` | Close the toast. |
| Look | `button`, `link`, `icon_button`, `icon`, `color`, `tooltip` | `Button`, `Link`, `IconButton`, `Icon`, `Color`, `Tooltip` | `button`, `link`, `iconButton`, `icon`, `color`, `tooltip` | Choose how it appears. |

These belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Toasts | `notifications_position` | `NotificationsPosition` | `notificationsPosition` | Move the toasts. |
| Bell | `database_notifications`, `database_notifications_position` | `DatabaseNotifications`, `DatabaseNotificationsPosition` | `databaseNotifications`, `databaseNotificationsPosition` | Add the bell and place it. |
| Count | `database_notifications_polling_interval`, `without_database_notifications_polling` | `DatabaseNotificationsPollingInterval`, `WithoutDatabaseNotificationsPolling` | `databaseNotificationsPollingInterval`, `withoutDatabaseNotificationsPolling` | Choose how often the bell asks, or stop it. |
