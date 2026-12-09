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

Check the events, notifications, broadcasts and persisted activity produced by panel requests with framework fakes and Halogen assertions.

Before you start: [Set up tests](set-up.md) and read the framework's [fake setup](https://laravel.com/rust/docs/0.x/testing.md#fakes).

## Assert a write event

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

`assert_write_event::<E>(&events, predicate)` checks the event fake for a matching [write event](../reference/events.md): `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` or `BulkActionRan`. A failure lists recorded events of that type.

Write events identify the panel, resource, record and actor. Their changes contain before and after values, available through `change(field)`; secrets appear as `[redacted]`. Transactional events reach the fake on commit, so rolled-back writes leave none. An unchanged save dispatches no `RecordUpdated`, which `events.assert_not_dispatched::<RecordUpdated>()` checks.

The event fake prevents listeners from running, including Halogen's undo and activity listeners. Test their original writes without the event fake; start it afterwards when checking an [undo](actions.md#undo-a-run).

## Assert a security event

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

`assert_security_event::<E>(&events, predicate)` matches a [security event](../production/security.md) in the same way. These cover authentication, registration, password and email changes, impersonation, access denials, export downloads and import starts. [Events](../reference/events.md) lists their payloads.

Login routes remain outside the tenant, so tenant-panel login tests also post to `/admin/login`.

## Assert a database notification

Start the framework notification fake, then use `assert_database_notification_sent::<T>(&user, predicate)` or `assert_database_notification_not_sent::<T>(&user)`. `T` is `halogen::Notification` for `send_to_database`, or your notification type with a `#[via(halogen::Database)]` channel.

The sent assertion's predicate reads the drawer's `schema::Notification`: title, body, status, icon and actions. Links preserve the panel and tenant context. Immediate and queued sends are both recorded; sends queued in a transaction count only on commit. For example, after running an export, match its "Export ready" title.

Without a fake, [database notifications](../notifications/database.md) are stored for the drawer. Page props carry `unreadDatabaseNotificationsCount`; fetch `databaseNotifications` with `reload_only(&["databaseNotifications"])` to inspect the drawer.

## Assert what the panel broadcasts

With `laravel::broadcast::fake()`, use `assert_record_broadcast::<OrderResource, User>(order.id)` to match `RecordsChanged` on the record's channel, or the resource channel when no record channel can be formed. Pass the primary key. `assert_notification_broadcast(&staff, "Export ready")` matches a notification on the user's channel.

For [live data](../realtime-and-collaboration/live-data.md), inspect channel metadata on pages configured for Reverb and post to `/admin/broadcasting/auth` as permitted and denied users. Tenant channels include the tenant segment after the panel segment. Browser-to-browser form presence does not pass through the server; check it in a [browser test](browser-tests.md).

## Assert the activity log

On the selected `TestPanel`, call `assert_activity_logged::<R>(&primary_key, predicate).await` or `assert_activity_not_logged::<R>(&primary_key).await`. These read the configured [activity store](../realtime-and-collaboration/activity-log.md); they panic when no log is configured or the expectation fails.

The predicate receives `LoggedActivity`, including actor, batch, tenant and changes. Use `changed(field)` or `change(field)` to inspect values, and match its event against `Created`, `Updated`, `Deleted`, `ActivityEvent::action::<A>()` or `ActivityEvent::bulk_action::<A>()`. Activity is written in the original transaction, so rollback removes it too.

## Test a discussion

Use these helpers for a [discussion](../realtime-and-collaboration/discussions.md):

| Helper | Request |
|---|---|
| `discussion::<R>(key)`, `page_discussion::<P>()` | Read the latest discussion page |
| `post_message::<R>(key, input)`, `post_page_message::<P>(input)` | Post `MessageInput::new(body)` |
| `mention_candidates::<R>(key, search)` | Search eligible mention recipients |

Build replies with `reply_to(id)`, legitimate mentions with `mention(&user)`, and forged mentions with `mention_key(key)`. Posts return `201`; `unnotified` names mentions that sent no notification. Requests use the record's read and discussion permissions: out-of-scope records return `404`, policy denials `403`.

Choose a fake for each side effect:

- Notification fake: `assert_discussion_notified`, `assert_discussion_notified_where` and `assert_not_notified` check recipients. `deliver_discussion_notification(&user)` delivers the first queued notification and rechecks read access.
- Mail fake: `assert_discussion_mailed` and `assert_discussion_not_mailed` check a panel with `discussion_mail`.
- Broadcast fake: `assert_discussion_broadcast::<R, User>(key)` checks discussion changes on the record channel.

## Test a shared draft

For a [collaborative field](../realtime-and-collaboration/collaborative-editing.md), name the resource, record route key and typed field column:

- `collaboration_draft::<R>(key, field)` reads draft state, or `null` before initialization.
- `start_draft::<R>(key, field, &update)` supplies initial state and reports whether it was accepted.
- `sync_draft::<R>(key, field, &update)` submits later edits and reports acceptance.

Updates use Yjs encoding v1, which `yrs` can produce. Requests require update access, an unlocked form and an editable field.

Broadcast assertions use the primary key instead of the route key. `assert_draft_synced::<R, User>(key, field)` checks that an update was relayed without writing the record; `assert_draft_not_synced` checks that none was relayed. `assert_attachments_settled` checks the save and the draft update that replaces image tokens with stored paths.

## See also

- Reference: [Events](../reference/events.md)
- Guide: [Send database notifications](../notifications/database.md)
- Guide: [Keep lists and forms live](../realtime-and-collaboration/live-data.md)
- Guide: [Test actions](actions.md)
