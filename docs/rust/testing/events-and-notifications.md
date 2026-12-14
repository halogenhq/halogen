---
title: Test events, notifications and collaboration
description: Assert write and security events, notification delivery, broadcasts and collaborative state.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Choose a fake for the effect you want to check. In a [test application](set-up.md), keep the fake alive until you have inspected the events, deliveries or broadcasts from the request.

## Assert a write event

Create the staff member, customer and order before installing `event::fake()`. Import `RecordUpdated` and `ActionRan` from `halogen::events`. Use the first to check a customer move and the second to check a shipment.

::include[../../../rust/examples/shop/docs/testing/tests/samples/events_and_notifications.rs#testing/events-and-notifications/1]{meta='title="tests/customers.rs"'}

The update sends only `country`. When testing Shop's full Edit form, send the customer's name and email too. Both are required. Check that the actor matches the staff member and that the country changed to Japan.

The shipment runs `MarkAsShipped` with the order number and empty input. Its predicate checks the resource slug and the change to shipped. If a predicate fails to match, `assert_write_event` shows the events the fake received.

A [write](../concepts/writes.md) that changes nothing emits no `RecordUpdated`. Transactional events arrive on commit and secret values stay redacted. Faking events suppresses listeners that record activity and undo. To test an undo, install the fake after the original write.

## Assert a security event

Send the staff member's email and a wrong password to the login URL. Even on a tenant panel, use the outer panel's URL. Check for a `422` and match the login on `LoginFailed` to the email you submitted.

::include[../../../rust/examples/shop/docs/testing/tests/samples/events_and_notifications.rs#testing/events-and-notifications/2]{meta='title="tests/login.rs"'}

`assert_security_event` also covers account changes, denied requests, exports and imports. See the [event payloads](../reference/events.md).

## Assert a database notification

Pass the recipient and a predicate to the notification fake's `assert_database_notification_sent::<T>`. Match the drawer's title, body, status, icon and actions. Use the negative assertion to check who received nothing. Both immediate and queued notifications count. Wait for commit inside a transaction.

To check delivery through the store, read `unreadDatabaseNotificationsCount` and reload `databaseNotifications`. Follow the links and check the panel and tenant.

## Assert what the panel broadcasts

For an order, pass its primary key to `assert_record_broadcast::<R, User>`. The order number identifies the record in URLs. Use `assert_notification_broadcast` for a notification.

Check channel access with users on both sides of the policy. Exercise focus changes between windows [in a browser](browser-tests.md).

## Assert the activity log

Configure an activity store on the panel. The async `assert_activity_logged` and `assert_activity_not_logged` helpers panic without one. Match the actor, tenant, batch and event on `LoggedActivity`. Inspect individual fields with `changed` or `change`. Roll back a write and verify the log has no entry for it.

## Test a discussion

Read a discussion on a page or resource. Post a `MessageInput` with `reply_to` or `mention`. A successful post returns `201`. Check `unnotified` for mentions without delivery. Try an invalid recipient with `mention_key`, a denied request for `403` and a record outside the scope for `404`.

Inspect notification, mail and broadcast fakes independently. Revoke read access before `deliver_discussion_notification` to verify that queued delivery checks permission again.

## Test a shared draft

Call `collaboration_draft`, `start_draft` and `sync_draft` with the record's route key and typed field. The user needs update access, an unlocked form and an editable field. Send Yjs v1 updates, for example from `yrs`.

Use `assert_draft_synced` to check that an edit reached collaborators without writing the record. Match broadcasts by primary key. After a save, use `assert_attachments_settled` to check that stored paths replaced the upload tokens.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
