---
title: Test events, notifications and collaboration
description: Assert write and security events, notification delivery, broadcasts, the activity log and collaborative state.
type: how-to
related:
  - testing/index
  - reference/events
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Choose a fake for the effect you want to check. In a [test application](set-up.md), keep the fake alive until you have inspected the events, deliveries or broadcasts of the request. The kit's assertions on each fake come with the prelude, as traits named for what they assert, such as `AssertsDatabaseNotifications` on the notification fake.

## Assert a write event

Create the staff member, the customer and the order, and open the customer's Edit page, before you install `event::fake()`. Import `RecordUpdated` and `ActionRan` from `halogen::events`, and `assert_write_event` from `halogen::testing`. The first event checks a customer's move and the second a shipment.

::include[../../../rust/examples/shop/docs/testing/tests/samples/events_and_notifications.rs#testing/events-and-notifications/1]{meta='title="tests/customers.rs"'}

The update sends what the Edit page submits with the country changed, so the customer's required name and email go with it. The predicate checks that the actor is the staff member and that the country changed to Japan.

The shipment runs `MarkAsShipped` with the order number and empty input. Its predicate checks the resource's slug and the change to shipped. When no event matches, `assert_write_event` lists the events that the fake received.

A [write](../../getting-started/how-it-works.md#writes) that changes nothing emits no `RecordUpdated`. Transactional events arrive on commit, and secret values stay redacted. Faking events stops the listeners that record activity and undo. To test an undo, install the fake after the original write.

## Assert a security event

Send the staff member's email and a wrong password to the login URL. Even on a tenant panel, use the outer panel's URL. Check for a `422` and match the `LoginFailed` to the email you submitted.

::include[../../../rust/examples/shop/docs/testing/tests/samples/events_and_notifications.rs#testing/events-and-notifications/2]{meta='title="tests/login.rs"'}

`assert_security_event` covers account changes, denied requests, exports and imports too. See the [event payloads](../../reference/events.md).

## Assert a database notification

Pass the recipient and a predicate to the notification fake's `assert_database_notification_sent::<T>`, which `AssertsDatabaseNotifications` adds. Match the drawer's title, body, status, icon and actions. Use `assert_database_notification_not_sent` to check who received nothing. Immediate and queued notifications both count. Inside a transaction, wait for the commit.

To check delivery through the store, read `unreadDatabaseNotificationsCount` and reload `databaseNotifications`. Follow the links and check the panel and the tenant.

## Assert what the panel broadcasts

For an order, pass its primary key to `assert_record_broadcast::<R, User>`, from `AssertsHalogenBroadcasts` on the broadcast fake. The order number names the record in URLs, not in broadcasts. Use `assert_notification_broadcast` for a notification.

Check channel access with users on both sides of the policy. Exercise focus changes between windows [in a browser](browser-tests.md).

## Assert the activity log

Configure an activity store on the panel. `app.halogen().assert_activity_logged::<R>(key, matches).await` and `assert_activity_not_logged` read it, and panic when the panel keeps none. Match the actor, the origin, the tenant, the batch and the event on `LoggedActivity`. Check a field with `changed(Order::shipping_country)`, or read its values with `change`. Roll back a write and verify that the log holds no entry for it.

## Test a discussion

Read a discussion on a page or a resource. Post a `MessageInput` with `reply_to` or `mention`. A successful post returns `201`. Check `unnotified` for mentions without delivery. Try an invalid recipient with `mention_key`, a denied request for `403` and a record outside the scope for `404`.

Inspect the notification, mail and broadcast fakes apart, with `AssertsDiscussionNotifications`, `AssertsDiscussionMail` and `AssertsDiscussionBroadcasts`. Revoke read access before `deliver_discussion_notification` to verify that a queued delivery checks permission again.

## Test a shared draft

Call `collaboration_draft`, `start_draft` and `sync_draft` with the record's route key and typed field. The user needs update access, an unlocked form and an editable field. Send Yjs v1 updates, for example from `yrs`.

Use `assert_draft_synced`, from `AssertsCollaboration`, to check that an edit reached collaborators without writing the record. Match broadcasts by primary key. After a save, use `assert_attachments_settled` to check that stored paths replaced the upload tokens.

## See also

- **Reference** [Server events](../../reference/events.md)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
