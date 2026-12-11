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

Use framework fakes to inspect the side effects of authorized panel requests. Start with [test setup](set-up.md) and the [write lifecycle](../concepts/writes.md).

## Assert a write event

`assert_write_event::<E>(&events, predicate)` finds a matching event and lists recorded events on failure. Inspect actor, resource and `change(field)` before/after values. Secrets are redacted. Transactional events arrive on commit; unchanged saves emit no `RecordUpdated`.

The event fake suppresses listeners, including undo and activity work. Run the original write without that fake when its listeners are the subject, or start the fake after it for undo assertions.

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

## Assert a security event

`assert_security_event` checks typed authentication, account, access-denial, import and export events. Login requests use the outer panel path even with tenants. See the [event catalogue](../reference/events.md) for payload fields.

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

## Assert a database notification

With the notification fake, call `assert_database_notification_sent::<T>(&user, predicate)` or its not-sent counterpart. Match the drawer schema’s title, body, status, icon and actions. Queued and immediate sends are recorded; transactional sends count after commit.

Without a fake, inspect `unreadDatabaseNotificationsCount` and reload `databaseNotifications` for the drawer. Links retain originating panel and tenant.

## Assert what the panel broadcasts

With the broadcast fake, call `assert_record_broadcast::<R, User>(primary_key)` or `assert_notification_broadcast`. These use primary keys, rather than resource route keys. Test channel metadata and authorization with permitted and denied users. Browser-to-browser focus events need browser tests.

## Assert the activity log

Call the selected panel’s async `assert_activity_logged` or `assert_activity_not_logged`. A missing configured store panics. Match `LoggedActivity` actor, batch, tenant, event and changes with `changed` or `change`. Activity shares the write transaction, so rollback removes it.

## Test a discussion

Read and post through resource or page discussion helpers. Build `MessageInput` with `reply_to`, `mention` or forged `mention_key`. Posts return `201`; `unnotified` identifies mentions without delivery. Scoped records return `404`, denials `403`.

Notification, mail and broadcast fakes expose discussion-specific assertions. `deliver_discussion_notification` delivers queued work and rechecks read access. Test lost access between dispatch and delivery.

## Test a shared draft

Use `collaboration_draft`, `start_draft` and `sync_draft` with the resource route key and typed field. Supply Yjs v1 updates, which `yrs` can encode. The request requires update access, an unlocked form and an editable field.

Broadcast assertions instead take the primary key. `assert_draft_synced` checks relay without a record write; its negative counterpart checks absence. `assert_attachments_settled` checks the save and replacement of upload tokens with stored paths.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
