---
title: Notifications
description: Show feedback after a save, keep messages in the bell or reach a user's open tabs.
type: how-to
related:
  - panels/realtime
  - panels/languages
  - actions/results
  - shared/routes
filament: Notification
api:
  rust: halogen::Notification
  go: halogenhq.dev/halogen.Notification
---

Use a toast for the person making a change, the bell for a message to keep and a broadcast to reach open tabs.

## Toasts

Return :rust[`ActionResult::success` or `ActionResult::danger`]:go[`action.Success` or `action.Danger`] for a short outcome. Use :rust[`ActionResult::notify`]:go[`action.Notify`] for a complete notification.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/mark_as_shipped.go#panels/notifications/toasts-1]{meta='title="admin/mark_as_shipped.go"'}

From a hook or handler call :rust[`send`]:go[`Send`] inside the panel request. The next page receives the request's toasts together in send order.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/products.go#panels/notifications/toasts-2]{meta='title="admin/products.go"'}

Move the stack from the bottom end with :rust[`notifications_position`]:go[`NotificationsPosition`]. Choose top or bottom and start, center or end. Start and end follow the reading direction.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/admin/panel.go#panels/notifications/toasts-3]{meta='title="admin/panel.go"'}

Customize [failed requests](index.md#errors) separately. Field validation keeps its own errors.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/toasts-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/toasts/errors/panel.go#panels/notifications/toasts-4]{meta='title="admin/panel.go"'}

## Database notifications [#database]

:::rust
Run `laravel halogen:install --notifications` to generate the model and migration.
:::

:::go
Run `laravel make:migration create_notifications_table`. Keep `read_at` nullable so the bell can count unread messages.
:::

::include[../../rust/examples/shop/src/models/database_notification.rs#panels/notifications/database-2]{meta='title="src/models/database_notification.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#panels/notifications/database-2]{meta='title="database/migrations/2026_12_10_012000_create_notifications_table.go"'}

Run `laravel migrate` and register the store with :rust[`database_notifications`]:go[`DatabaseNotifications`]. :go[One store holds the messages of one user type. A panel of another type that shares it shows no bell and stores none.]

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/panel.go#panels/notifications/database-3]{meta='title="admin/panel.go"'}

Use :rust[`send_to_database`]:go[`SendToDatabase`] for immediate storage. Set the [recipient language](languages.md) when it differs from the sender's.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-4]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/stock.go#panels/notifications/database-4]{meta='title="admin/stock.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-5]{meta='preview="The database notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/stock.go#panels/notifications/database-5]{meta='title="admin/stock.go"'}

### Queue delivery

For several recipients, call :rust[`queue_to_database`]:go[`QueueToDatabase`] to use each person's language. The sold-out alert uses Laravel's queue directly with a fixed title. Run a [worker](../test-and-deploy/workers.md) to deliver it after commit.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-6]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/sold_out.go#panels/notifications/database-6]{meta='title="admin/sold_out.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-7]{meta='preview="The database notification shown as a danger toast titled Pulse Sport Earbuds sold out."'}

::include[../../go/examples/shop/docs/panels/notifications/database/admin/sold_out.go#panels/notifications/database-7]{meta='title="admin/sold_out.go"'}

A Laravel notification can also supply the message for the database channel.

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-8]{meta='title="src/notifications/order_cancelled.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/notifications/order_cancelled.go#panels/notifications/database-8]{meta='title="notifications/order_cancelled.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-9]{meta='preview="The database notification shown as a danger toast titled Order #10263 was cancelled."'}

::include[../../go/examples/shop/docs/panels/notifications/database/notifications/order_cancelled.go#panels/notifications/database-9]{meta='title="notifications/order_cancelled.go"'}

### Manage the bell

The drawer lets users mark messages read or unread and remove them. The unread count refreshes every 30 seconds.

| Option | Rust | Go | Does |
|---|---|---|---|
| Interval | `database_notifications_polling_interval` | `DatabaseNotificationsPollingInterval` | Sets a delay of at least one millisecond. |
| Stop polling | `without_database_notifications_polling` | `WithoutDatabaseNotificationsPolling` | Keeps refreshes on visits. |
| Bell | `database_notifications_position` | `DatabaseNotificationsPosition` | Moves the bell to the sidebar. |

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/polling/panel.go#panels/notifications/database-10]{meta='title="admin/panel.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/database-11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/bell/panel.go#panels/notifications/database-11]{meta='title="admin/panel.go"'}

Schedule a daily prune by read date to keep unread messages.

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-12]{meta='title="src/console/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/commands/schedule.go#panels/notifications/database-12]{meta='title="commands/schedule.go"'}

Check recipients and content with the notification fake.

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-13]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/tests/stock_test.go#panels/notifications/database-13]{meta='title="tests/stock_test.go"'}

## Broadcast notifications [#broadcast]

Enable [broadcasting](realtime.md#set-up) on the receiving panel.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/panel.go#panels/notifications/broadcast-1]{meta='title="admin/panel.go"'}

A broadcast shows a toast in the recipient's connected tabs and refreshes the unread count. Store a copy first if the recipient must see it after signing in later. A broadcast failure leaves that copy in place.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-2]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/stock.go#panels/notifications/broadcast-2]{meta='title="admin/stock.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-3]{meta='preview="The broadcast notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/stock.go#panels/notifications/broadcast-3]{meta='title="admin/stock.go"'}

Send to each recipient separately. Each user has a private channel.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-4]{meta='title="src/admin/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/sold_out.go#panels/notifications/broadcast-4]{meta='title="admin/sold_out.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/broadcast-5]{meta='preview="The broadcast notification shown as a danger toast titled Pulse Sport Earbuds sold out."'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/admin/sold_out.go#panels/notifications/broadcast-5]{meta='title="admin/sold_out.go"'}

Check delivery with the broadcast fake.

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/broadcast-6]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/tests/stock_test.go#panels/notifications/broadcast-6]{meta='title="tests/stock_test.go"'}

## Options

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-1]{meta='title="src/notifications/saved.rs" preview="An info toast titled Saved."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/saved.go#panels/notifications/reference-1]{meta='title="notifications/saved.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Title | `Notification::new` | `NewNotification` | Starts an informational message. |
| Status | `status` | `Status` | Sets the default icon and its color. |
| Body | `body`, `markdown_body` | `Body`, `MarkdownBody` | Adds text or server-sanitized Markdown. |
| Background | `color` | `Color` | Tints the message. |
| Symbol | `icon`, `icon_color` | `Icon`, `IconColor` | Overrides the status icon or its color. |
| Follow-up | `actions` | `Actions` | Adds links and commands. |
| Lifetime | `duration`, `persistent` | `Duration`, `Persistent` | Sets a timeout or requires dismissal. |

### Show the outcome

Use success for a completed shipment, warning for a stock problem and danger for a failure.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-2]{meta='preview="A success toast titled Order #10263 shipped."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipped.go#panels/notifications/reference-2]{meta='title="notifications/shipped.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-3]{meta='preview="A warning toast titled Pulse Sport Earbuds is out of stock."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/out_of_stock.go#panels/notifications/reference-3]{meta='title="notifications/out_of_stock.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-4]{meta='preview="A danger toast titled Order #10263 could not be shipped."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipping_failed.go#panels/notifications/reference-4]{meta='title="notifications/shipping_failed.go"'}

Add details beneath the title or emphasize an instruction.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-5]{meta='preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/stock.go#panels/notifications/reference-5]{meta='title="notifications/stock.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-6]{meta='preview="An info-tinted Gift order toast with order number #10263 in bold in its body."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/gift.go#panels/notifications/reference-6]{meta='title="notifications/gift.go"'}

Choose a shipping icon and optionally override its color.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-7]{meta='preview="An Order #10263 shipped toast with a truck icon."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipping.go#panels/notifications/reference-7]{meta='title="notifications/shipping.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-8]{meta='preview="An Order #10263 shipped toast with a primary-colored truck icon."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/shipping_colored.go#panels/notifications/reference-8]{meta='title="notifications/shipping_colored.go"'}

### Offer a next step

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-9]{meta='preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/order.go#panels/notifications/reference-9]{meta='title="notifications/order.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Appearance | `button`, `link`, `icon_button` | `Button`, `Link`, `IconButton` | Chooses how to show the action. |
| Details | `label`, `icon`, `color`, `tooltip` | `Label`, `Icon`, `Color`, `Tooltip` | Sets the caption, symbol, color and hint. |
| Destination | `url`, `open_url_in_new_tab` | `URL`, `OpenURLInNewTab` | Opens a link, optionally in another tab. |
| Command | `run` | `RunURL` | Posts to a record action without a modal. |
| Read state | `mark_as_read`, `mark_as_unread` | `MarkAsRead`, `MarkAsUnread` | Updates the stored message. |
| Dismiss | `close` | `Close` | Closes the toast on selection. |

Use relative, HTTP, HTTPS, `mailto` or `tel` links. Register a record action that takes no input under :rust[`record_actions`]:go[`RecordActions`]. Its policy and rate limit still apply. A run keeps the toast open unless you ask it to close. A link dismisses it.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/reference/admin/orders.go#panels/notifications/reference-10]{meta='title="admin/orders.go"'}

Keep a download available until dismissal or give a confirmation a longer timeout.

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-12]{meta='preview="A success toast titled Price list ready with a Download link and a close button."'}

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/price_list.go#panels/notifications/reference-12]{meta='title="notifications/price_list.go"'}

::include[../../rust/examples/shop/docs/panels/src/notifications.rs#panels/notifications/reference-13]

::include[../../go/examples/shop/docs/panels/notifications/reference/notifications/saved_for_ten_seconds.go#panels/notifications/reference-13]{meta='title="notifications/saved.go"'}
