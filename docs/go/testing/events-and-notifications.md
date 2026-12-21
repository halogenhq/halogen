---
title: Test events, notifications and collaboration
description: Assert write and security events, notification delivery, broadcasts and collaborative state.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Use Laravel Go's fakes to inspect the side effects of the panel's requests. Start with [test setup](set-up.md) and [the life of a write](../../getting-started/how-it-works.md#writes).

## Assert a write event

Install `eventtest.New(client)` before the request, then `halogentest.AssertWriteEvent(t, events, match)` finds a `RecordCreated`, `RecordUpdated` or `RecordDeleted` that `match` accepts, and lists the events it recorded when none does. Match its panel's path, resource's slug, record's key, actor's ID, `Origin` and `Changes`. `Change(field)` gives a field's value before and after as JSON, with a secret's redacted. The zero `Origin` is the panel's own pages, and a write through [`halogentest.NewMCP`](mcp.md) or [`halogentest.NewAPI`](http-api.md) carries the client's. An event inside a transaction is recorded when the transaction commits, and a save that changes no field dispatches no `RecordUpdated`. `AssertActionEvent` does the same for an action's `ActionRan` and a bulk action's `BulkActionRan`.

The event fake records the events instead of running their listeners, the undo's and the activity log's included. Run the write without the fake when its listeners are what you test, or install the fake after it.

::include[../../../go/examples/shop/docs/testing/events-and-notifications/tests/customers_test.go#testing/events-and-notifications/1]{meta='title="tests/customers_test.go"'}

## Assert a security event

`halogentest.AssertSecurityEvent(t, events, match)` checks the events of logins, accounts, denied access, imports and exports, such as `LoginFailed`, `AuthorizationDenied` and `ExportDownloaded`. The login answers at the panel's own path, outside any tenant. [Server events](../../reference/events.md) lists each event's fields.

::include[../../../go/examples/shop/docs/testing/events-and-notifications/tests/login_test.go#testing/events-and-notifications/2]{meta='title="tests/login_test.go"'}

## Assert a database notification

Install `notificationtest.New(client)`, then call `halogentest.AssertDatabaseNotificationSent[T](t, notifications, user, match)` or `AssertDatabaseNotificationNotSent[T]`. `T` is `*halogen.Notification` for one that `SendToDatabase` sent, or your own notification whose messages include Halogen's. `match` reads the drawer's schema: its title, body, status, icon and actions. A notification sent at once counts as a queued one.

Without a fake, read the page's `unreadDatabaseNotificationsCount`, and reload `databaseNotifications` for the drawer. A notification's links keep the panel and the tenant it was sent from.

## Assert what the panel broadcasts

Install `broadcasttest.New(client)`, then call `halogentest.AssertRecordBroadcast(t, broadcasts, slug, key)` for a record's change on its channel, or `AssertNotificationBroadcast(t, broadcasts, user, title)` for a notification on the user's private channel. A record broadcast takes the record's primary key, not its route key. Test a channel's authorization with a user who may join it and one who may not. What another open browser does with a broadcast belongs to a [browser test](browser-tests.md).

## Assert the activity log

`halogentest.AssertActivityLogged(t, ctx, log, panel, slug, key, match)` finds the entry of a record's timeline that `match` accepts and returns it, and `AssertActivityNotLogged` checks that the timeline is empty. `log` is the panel's activity store. Match the entry's actor, origin, batch, tenant, event and changes. The entry is written in the write's transaction, so a write that rolls back leaves none. `AssertActivityQueued` returns the job of an entry that the queue writes, for `client.Attempt` under the queue fake.

## Test a discussion

`halogentest.Discussion(browser, record)` reads a record's discussion and `PostMessage(browser, record, message)` posts in it; `PageDiscussion` and `PostPageMessage` serve a page's. Build the message with `NewMessageInput(body)` and its `ReplyTo`, `Mention` or `MentionKey`, the last for a forged mention. A post answers `201`, with the mentions that notified nobody in its `unnotified`. A record outside the resource's scope answers `404` and a denied user `403`.

`AssertDiscussionNotified`, `AssertDiscussionMailed` and `AssertDiscussionBroadcast` check the notification, the mail and the live message through their fakes. `DeliverDiscussionNotification` delivers a queued notification as the worker does, and checks again that the user may read the discussion, so a test can take a user's access away between the post and the delivery.

## Test a shared draft

`halogentest.CollaborationDraft(browser, record, field)`, `StartDraft` and `SyncDraft` read and send the draft of a collaborative field, with Yjs updates in their first encoding. A request needs the user's update access to the record, a form that isn't locked and a field they may edit.

The broadcast assertions take the record's primary key. `AssertDraftSynced` checks that an update reached the draft and wrote no record, and `AssertDraftNotSynced` that it didn't. `AssertAttachmentsSettled` checks that a save wrote the record and put the images' stored paths in place of their upload tokens in the draft.

## See also

- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
- Reference: [Server events](../../reference/events.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
