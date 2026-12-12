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

Broadcast a notification when a user should see an event while their panel is open. Store the message too when it must survive a closed page.

Before you start, configure [Laravel for Go's broadcasting](https://laravel.com/go/docs/0.x/broadcasting#configuration) with a Reverb connection, and run a queue worker. [Keep database notifications](database.md) sets up the store that the bell reads.

## Enable reception on the panel

Register database notifications and broadcasting on each receiving panel:

::include[../../../go/examples/shop/docs/notifications/broadcast/admin/panel.go#notifications/broadcast/1]{meta='title="admin/panel.go"'}

The unread-count prop subscribes the page to the private `halogen-user.{key}` channel, where a notification arrives as the `halogen.notification` event. Channel authorization admits only that user, through the panel's middleware and broadcast auth route, such as `POST /admin/broadcasting/auth`. [Channels, events and broadcast payloads](../../shared/broadcasts.md) describes the channel and the event.

The panel reads the application's default broadcast connection when it registers. Pages connect only when that connection is Reverb's with an application key; the panel then shares the server's address and key with its members and allows the server's origin in its Content Security Policy's `connect-src`. With any other connection, the pages don't connect and the bell polls.

## Send durable and live feedback

`Notification.Broadcast(ctx, user)` sends the message through the application's default broadcast connection and its queue. To retain the message too, store it before broadcasting it:

::include[../../../go/examples/shop/docs/notifications/broadcast/admin/stock.go#notifications/broadcast/2]{meta='title="admin/stock.go"'}

Neither send changes the notification, so the same value stores and broadcasts. `EditURL` builds the product's URL in the panel of the request on `ctx`, so call the helper while the panel serves a request, such as in an action's `Handle`.

The connected page displays the content as a toast:

::include[../../../go/examples/shop/docs/notifications/broadcast/admin/stock.go#notifications/broadcast/3]{meta='title="admin/stock.go"'}

A live event also refreshes the unread database count after any write in progress finishes. Storing first lets that refresh include the message. The operations are separate: a broadcast failure doesn't undo successful storage. Inside a database transaction, the broadcast waits for the outermost transaction to commit, and a rollback discards it.

The recipient receives the event in each connected panel configured for delivery. Closed or disconnected pages miss it. A notification grants no access to the record its link opens.

## Address several recipients

`Broadcast` takes one recipient. Query the intended audience and broadcast the same notification to each user:

::include[../../../go/examples/shop/docs/notifications/broadcast/admin/sold_out.go#notifications/broadcast/4]{meta='title="admin/sold_out.go"'}

The message appears with danger styling:

::include[../../../go/examples/shop/docs/notifications/broadcast/admin/sold_out.go#notifications/broadcast/5]{meta='title="admin/sold_out.go"'}

Each recipient gets a separate private-channel delivery. The admin predicate excludes staff, so test that audience separately from the notification's wording.

## Handle delivery failures

Broadcasting checks action URLs before dispatch. Only relative URLs and `http`, `https`, `mailto` and `tel` schemes are allowed. An unsafe URL returns an error and broadcasts nothing:

```text
halogen: the restock action of the notification "Pulse Sport Earbuds is running low" opens javascript:alert(1): a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel
```

An invalid connection or a queue failure returns its error too.

`BROADCAST_CONNECTION` chooses the connection. `reverb` publishes to a Reverb server. `log` writes each broadcast to the log, and `discard`, the connection when `BROADCAST_CONNECTION` is unset, drops it without an error. Neither of those two signs a private-channel subscription, so the pages don't connect and a broadcast produces no browser toast. Database messages remain available on subsequent visits or polls. [Laravel for Go's WebSockets guide](https://laravel.com/go/docs/0.x/websockets) covers the Reverb server.

## Test the recipient

Use `broadcasttest.New` to record broadcasts without a Reverb server. `halogentest.AssertNotificationBroadcast` asserts the notification's recipient and title:

::include[../../../go/examples/shop/docs/notifications/broadcast/tests/stock_test.go#notifications/broadcast/6]{meta='title="tests/stock_test.go"'}

The test exercises the helper's dispatch on the admin's private channel. [Laravel for Go's broadcast fake](https://laravel.com/go/docs/0.x/broadcasting#testing) asserts every other broadcast.

## Troubleshooting

For a missing toast, check both panel registrations, the default broadcast connection, the browser's Reverb connection, the queue worker and whether the recipient's page was connected at delivery. For an error returned by `Broadcast`, inspect the reported connection, queue or action URL failure before retrying.

## See also

- How-to: [Keep database notifications](database.md)
- Reference: [Channels, events and broadcast payloads](../../shared/broadcasts.md)
- Reference: [HTTP routes and endpoint behavior](../../shared/routes.md)
