---
title: Test events, notifications and realtime
description: Assert on write and security events, database notifications, broadcasts, activity logs, discussions and shared drafts.
type: how-to
related:
  - reference/events
  - notifications/database
  - realtime-and-collaboration/live-data
  - realtime-and-collaboration/discussions
prerequisites:
  - testing
---

Test what a request sets off beyond its response: the events it dispatches, the notifications it sends, what it broadcasts and logs, all through the framework's fakes.

Before you start: [Set up tests](set-up.md). Each section here starts one of the framework's fakes, as its [testing guide](https://laravel.com/rust/docs/0.x/testing.md#fakes) describes.

## Assert a write event

Creates, updates, deletes and action runs each dispatch a [write event](../reference/events.md): `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` or `BulkActionRan`. With the framework's event fake recording, `assert_write_event::<E>(&events, matches)` looks for an event of type `E` that the closure accepts, and when none does, lists every event recorded:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::actions::MarkAsShipped;
use app::admin::resources::{CustomerResource, OrderResource};
use app::models::{Customer, Order, User};
use halogen::events::{ActionRan, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_move_and_a_shipment_leave_their_events(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let order = Order::factory().create().await?;

    let events = event::fake();
    app.halogen()
        .update::<CustomerResource>(
            customer.id,
            FormData::new().set(Customer::country, "Japan"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(staff.id)
            && event
                .change("country")
                .is_some_and(|change| change.new == "Japan")
    });

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_write_event::<ActionRan>(&events, |event| {
        event.resource == "orders"
            && event
                .change("status")
                .is_some_and(|change| change.new == "shipped")
    });
    Ok(())
}
```

Each event holds the panel's path, the resource's slug, the record's key, the `actor`'s key, and its `changes`, each field with its value before and after, read with `change(field)`. A secret value, such as a password, shows as `[redacted]`.

Write events are dispatched within the panel's transaction and reach the fake on commit, so a write that a hook rolled back records none, and a save that changes nothing, such as the autosave of a form nobody touched, dispatches no `RecordUpdated`, as the framework's `events.assert_not_dispatched::<RecordUpdated>()` confirms. While the fake records, no listener hears the events, the panel's own included: a run under the fake offers no [undo](actions.md#undo-a-run) and logs no activity, so a test of those starts the fake after the run.

## Assert a security event

The panel's [security events](../production/security.md) record logins that fail and succeed, lockouts, logouts, sign-ups, password resets, email changes and their reversals, password confirmations, impersonations, authorization denials, the downloads of exports and the starts of imports. `assert_security_event::<E>(&events, matches)` checks them as `assert_write_event` checks writes:

```rust,no_run,test_harness {title="tests/login.rs"}
use app::models::User;
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_wrong_password_is_on_the_trail(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    let events = event::fake();
    app.post("/admin/login")
        .json(json!({ "email": staff.email, "password": "wrong" }))
        .await
        .assert_unprocessable();
    assert_security_event::<LoginFailed>(&events, |event| event.login == staff.email);
    Ok(())
}
```

Every event and its fields are in [Events](../reference/events.md). The login belongs to the panel, before any tenant, so the request goes to `/admin/login` in a panel with tenants too.

## Assert a database notification

[Database notifications](../notifications/database.md) go over the framework's notification channels, whether `Notification::send_to_database` sends them or your own notification does through a `#[via(halogen::Database)]` method. The framework's notification fake catches them before anything is stored, and `DatabaseNotificationAssertions` reads them:

- `assert_database_notification_sent::<T>(&user, matches)` checks what the user would have stored, `T` being the sent notification's type, `halogen::Notification` or your own;
- `assert_database_notification_not_sent::<T>(&user)` checks that none reached the user.

The closure gets the `halogen::schema::Notification` that the user's drawer would show, with its `title`, `body`, `status`, `icon` and `actions`, whose links lead into the panel, under the tenant the notification was sent under. Sent at once or queued, a notification counts the same; one queued inside a transaction counts when the transaction commits, and not at all if it rolls back. A queued export, for one, ends with a notification that links the user to its file, which `notifications.assert_database_notification_sent::<Notification>(&staff, |sent| sent.title == "Export ready")` checks once the export ran.

With no fake in place, the notification lands in the user's drawer. Each page carries the unread count as `unreadDatabaseNotificationsCount`, and the drawer requests the `databaseNotifications` prop on its own, which `reload_only(&["databaseNotifications"])` loads.

## Assert what the panel broadcasts

`laravel::broadcast::fake()` records what a panel that [broadcasts](../realtime-and-collaboration/live-data.md) sends, and `BroadcastAssertions` reads it:

- `assert_record_broadcast::<OrderResource, User>(order.id)` takes the primary key and checks that a write broadcast a `RecordsChanged` for the record, on its resource's channel and on its own, `private-halogen.{panel}.{resource}.{key}`, which its open edit forms follow;
- `assert_notification_broadcast(&staff, "Export ready")` checks that a notification reached the user's open panels.

In a panel with tenants, the channels carry the tenant's segment after the panel's, and each tenant's endpoint authorizes them. A test that builds the application with Reverb's settings finds each live prop's channel in the page's metadata, and asks `POST /admin/broadcasting/auth` for it as each user, so that only the users the policy allows subscribe. What the forms tell one another of their fields goes from browser to browser and never reaches the server, so a [browser test](browser-tests.md) checks it.

## Assert the activity log

`ActivityLogAssertions` reads the [activity log](../realtime-and-collaboration/activity-log.md) of the panel the `TestPanel` names, as a record's timeline reads it:

- `app.halogen().assert_activity_logged::<OrderResource>(&order.id, |entry| entry.event == ActivityEvent::action::<MarkAsShipped>()).await` checks that an entry of the record matches;
- `assert_activity_not_logged::<R>(&key).await` checks that the record has none.

The predicate reads a `LoggedActivity`, with its `event` (`Created`, `Updated`, `Deleted`, `ActivityEvent::action::<A>()` or `ActivityEvent::bulk_action::<A>()`), its `actor`, the `batch` of a bulk run, the `tenant`, and its `changes`, read with `changed(field)` and `change(field)`. An entry is written in the transaction of the write it records, so a write that rolled back left none. The assertions take the record's primary key, and panic, listing the record's entries, when none matches or the panel keeps no log.

## Test a discussion

A [discussion](../realtime-and-collaboration/discussions.md) is JSON requests beside its record's or its page's pages, which these helpers send as its side sheet does:

- `discussion::<R>(key)` reads the newest page of a record's discussion, and `page_discussion::<P>()` the newest page of the page `P`'s;
- `post_message::<R>(key, message)` posts a `MessageInput` in a record's discussion, and `post_page_message::<P>(message)` in a page's: `MessageInput::new(body)`, a reply with `reply_to(id)`, and mentions with `mention(&user)`, as the picker sends them, or `mention_key(key)`, as a forged request might. Each answers `201` with the posted message, whose `unnotified` holds the mentions that notified nobody;
- `mention_candidates::<R>(key, search)` reads the picker's candidates, the users who may read the record.

Each answers as the record's own requests would: `404` outside the user's query scope, and `403` when the policy doesn't let them read or, for a post, discuss the record. What a message notifies goes through the framework's fakes:

- under `notification::fake()`, `assert_discussion_notified(&user)`, `assert_discussion_notified_where(&user, matches)` and `assert_not_notified(&user)` read the queued notifications, and `deliver_discussion_notification(&user)` delivers the first as the queue's worker would, checking again that the user may still read the discussion;
- under `mail::fake()`, `assert_discussion_mailed(&user)` and `assert_discussion_not_mailed(&user)` read the emails of a panel with `discussion_mail`;
- under `broadcast::fake()`, `assert_discussion_broadcast::<R, User>(key)` checks that a post, an edit or a delete broadcast on the record's channel.

## Test a shared draft

A [collaborative field](../realtime-and-collaboration/collaborative-editing.md)'s document syncs through JSON requests of its own, which three helpers send as the editor does, each naming the resource, the record's route key and the field's column:

- `collaboration_draft::<R>(key, field)` fetches the draft's whole state, or `null` before the document has one;
- `start_draft::<R>(key, field, &update)` starts the draft from a Yjs update, as the first browser to open the form does, and answers whether the draft took it;
- `sync_draft::<R>(key, field, &update)` sends a user's edits, and answers whether the draft took them.

The request helpers take route keys, such as `order.number`. The broadcast assertions take primary keys, such as `order.id`. The updates are Yjs’s first encoding, which the `yrs` crate writes. Each request asks what joining the document asks: the policy's `update`, a form that isn't locked, and a field the user may write. Under `broadcast::fake()`, `CollaborationAssertions` checks what reached the document's channel: `assert_draft_synced::<R, User>(key, field)`, `assert_draft_not_synced::<R, User>(key, field)`, and `assert_attachments_settled::<R, User>(key, field)`, which passes when a save put the stored paths of the images in the document in place of their tokens.

## See also

- Reference: [Events](../reference/events.md)
- Guide: [Send database notifications](../notifications/database.md)
- Guide: [Keep lists and forms live](../realtime-and-collaboration/live-data.md)
- Guide: [Test actions](actions.md)
