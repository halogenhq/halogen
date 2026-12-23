---
title: Testing Actions & Accounts
description: Test what your actions change, the events they send, how users log in and what each store may see.
type: how-to
related:
  - testing/index
  - testing/resources
  - actions/queued-actions
  - users/multi-factor-authentication
  - users/tenancy
---

## Introduction

An action changes your data with one click, so test what it changes and who may run it. This page also covers events, notifications, logins and tenants.

This test ships an order, checks the message and the order, then tries to ship it again:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/mark_as_shipped_test.go#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipOnceTest.php#test-and-deploy/test-actions/1]{meta='title="tests/Feature/ShipOnceTest.php"'}

The second request must answer `403`, because a shipped order can't ship again.

## Testing actions

### Checking the button

Compare a record that offers the action with one that doesn't:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/2]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/offers_test.go#test-and-deploy/test-actions/2]{meta='title="tests/offers_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipButtonTest.php#test-and-deploy/test-actions/2]{meta='title="tests/Feature/ShipButtonTest.php"'}

An action may also show but be disabled. Check it with :rust[`assert_record_action_disabled`, which also takes the message that explains why]:go[`AssertRecordActionDisabled`, which also takes the message that explains why]:php[`assertRecordActionDisabled`, which also takes the message that explains why]. For one that must work, use :rust[`assert_record_action_enabled`]:go[`AssertRecordActionEnabled`]:php[`assertRecordActionEnabled`]. If the action is a link, check its address with :rust[`assert_record_action_has_url`]:go[`AssertRecordActionHasURL`]:php[`assertRecordActionHasUrl`].

:::rust
Buttons in other places have their own checks:

- In the header of a resource, use `assert_header_action_visible` or `assert_header_action_hidden`.
- In the header of a page or a dashboard, use `assert_page_action_visible` or `assert_page_action_hidden`.
- To check that such a button works or not, use `assert_page_action_enabled` or `assert_page_action_disabled`.
- Above the selected rows, use `assert_bulk_action_visible` or `assert_bulk_action_hidden`. 

Check the text of any button with `assert_action_has_label`, and its color with `assert_action_has_color`.
:::

:::go
Buttons in other places have their own checks:

- In the header of a resource, use `AssertHeaderActionVisible` or `AssertHeaderActionHidden`.
- In the header of a page or a dashboard, use `AssertPageActionVisible` or `AssertPageActionHidden`.
- To check that such a button works or not, use `AssertPageActionEnabled` or `AssertPageActionDisabled`.
- Above the selected rows, use `AssertBulkActionVisible` or `AssertBulkActionHidden`. For one row, use `AssertBulkActionAllowed` or `AssertBulkActionNotAllowed`.

Check the text of any button with `AssertActionHasLabel`. To read everything about a button on a row, use `RecordActionState`.
:::

:::php
Buttons in other places have their own checks:

- In the header of a resource, use `assertHeaderActionVisible` or `assertHeaderActionHidden`.
- In the header of a page or a dashboard, use `assertPageActionVisible` or `assertPageActionHidden`.
- To check that such a button works or not, use `assertPageActionEnabled` or `assertPageActionDisabled`.
- Above the selected rows, use `assertBulkActionVisible` or `assertBulkActionHidden`. For one row, use `assertBulkActionAllowed` or `assertBulkActionNotAllowed`.
:::

### Running an action on many records

Select a record that the action accepts and one that it skips. Check both, and the message that counts them:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/3]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/bulk_test.go#test-and-deploy/test-actions/3]{meta='title="tests/bulk_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipSelectedTest.php#test-and-deploy/test-actions/3]{meta='title="tests/Feature/ShipSelectedTest.php"'}

:::rust
If your action takes the whole selection at once, use `call_bulk_collection_action`. To run it on every row that the list matches, use `call_bulk_action_on_matching`. To leave a few out, use `call_bulk_action_on_matching_except`. If only the warning matters to you, check it with `assert_partial`.
:::

:::php
To run the action on every row that the list matches, use `callBulkActionOnMatching`. To leave a few out, name them in `except`.
:::

### Running an action from another place

An action without a record runs with :rust[`call_resource_action`]:go[`CallResourceAction`]:php[`callResourceAction`]. :rust[An action in the header of a page runs with `call_page_action`.]:go[For an action in the header of a page, use `CallAction` with the page's address.]:php[For an action in the header of a page, send a `POST` to the page's address, followed by `/actions/` and the name of the action.]

:::rust
Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `versions`.
:::

:::go
Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `CallActionAsShown`.
:::

### Testing an action with a form

Read what the form starts with, send a wrong value, then a right one:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/modal]{meta='title="tests/restock.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/products/tests/restock_test.go#testing/actions-and-accounts/modal]{meta='title="tests/restock_test.go"'}

::include[../../php/examples/shop/tests/Samples/RestockTest.php#testing/actions-and-accounts/modal]{meta='title="tests/Feature/RestockTest.php"'}

:::go
This action fills nothing in, so `Fill` holds no quantity.
:::

:::php
This action fills nothing in, so `fill` holds no quantity. You may name an action by its class, or by its name as here.
:::

:::rust
A form may have [a second action in its footer](../actions/modals.md). Read its form with `footer_action_modal` and the values of the first form. Run it with `call_footer_action`.
:::

:::go
A form may have [a second action in its footer](../actions/modals.md). Read its form with `FooterActionModal` and the values of the first form. Run it with `CallFooterAction`.
:::

### Testing an action inside a form

An action beside a field changes the open form and saves nothing. This one fills the country of the chosen customer:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/form-action]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/form_action_test.go#testing/actions-and-accounts/form-action]{meta='title="tests/form_action_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerCountryTest.php#testing/actions-and-accounts/form-action]{meta='title="tests/Feature/CustomerCountryTest.php"'}

To run it on the Edit form, :rust[add `record` with the key]:go[add `Record` with the key]:php[set `action` to `update` and add `key` with the record's key]. :rust[For the form of a page, use `call_page_form_action`.]:go[You may also check its message with `AssertNotification`, and its next page with `AssertRedirect`.]

### Checking the result

Most actions end with a message. You have a check for each case:

:::rust
- `assert_notified` checks the status, such as success or danger, and the title.
- `assert_notification` checks the whole message, with its text, color and buttons.
- `assert_not_notified` checks that there is none.
- `assert_action_halted` checks that the action stopped with a danger message. The browser keeps the form open in this case, which only a [browser test](index.md#testing-in-a-browser) can see.

If the action sends the user to another page, check the address. A download answers `409` with the file's address in the `X-Inertia-Location` header.
:::

:::go
- `AssertNotified` checks the status, such as success or danger, and the title.
- `AssertNotification` checks the whole message, with its text, color and buttons.
- `AssertNotNotified` checks that there is none.
- `AssertActionHalted` checks that the action stopped with a danger message. The browser keeps the form open in this case, which only a [browser test](index.md#testing-in-a-browser) can see.

To read every message of a page, use `Toasts`. If the action sends the user to another page, check the address. A download answers `409` with the file's address in the `X-Inertia-Location` header.
:::

:::php
- `assertNotified` checks the status, such as `Status::Success` or `Status::Danger`, and the title.
- `assertNotNotified` checks that there is none.
- `assertSaved` checks that the action went through. It fails after a danger message or a wrong value.

If the action sends the user to another page, check the address with `assertRedirect`. A download answers `409` with the file's address in the `X-Inertia-Location` header.
:::

### Testing Undo

:::rust
If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `undo_url`. Then call `undo` with it as the same user, and check the record.

Use `forget_undo` to test a user who closes the message. For any other button in a message, use `toast_action_url`. Check that a button is missing with `assert_no_toast_action`.
:::

:::go
If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `UndoURL`. Then send a `POST` to it as the same user, and check the record.

Send a `DELETE` to the address to test a user who closes the message. For any other button in a message, use `ToastActionURL`. Check that a button is missing with `AssertNoToastAction`.
:::

:::php
If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `undoUrl`. Then send a `POST` to it as the same user, and check the record.

Send a `DELETE` to the address to test a user who closes the message. For any other button in a message, use `toastActionUrl`. Check that a button is missing with `assertNoToastAction`.
:::

### Testing a queued action

A [queued action](../actions/queued-actions.md) runs later, in the background. :rust[Fake the queue, run the action, then run its jobs yourself.]:go[Fake the queue, run the action, then run its jobs yourself.]:php[Fake the batches to check what waits. Without the fake, the `sync` queue of your tests runs the jobs at once, so you may check the result.] The user gets one message at the start and a notification at the end:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/queued-action]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/products/tests/archive_test.go#testing/actions-and-accounts/queued-action]{meta='title="tests/archive_test.go"'}

::include[../../php/examples/shop/tests/Samples/ArchiveProductsTest.php#testing/actions-and-accounts/queued-action]{meta='title="tests/Feature/ArchiveProductsTest.php"'}

A bulk action has one job for every 100 records, unless it handles the whole selection at once. The last step sends the notification.

:::rust
For an action of a page, use `queued_page_run`. For one of a relation manager, use `queued_relation_manager_run`.
:::

:::go
For an action of a relation manager, use `QueuedRelationManagerRun`. To check one record before the last step, use `AssertQueuedOutcome`.
:::

## Testing events [#events-and-notifications]

Halogen sends [events](../reference/events.md) when somebody saves a record or runs an action. This test checks who made each change, and what changed:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/customers_test.go#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/RecordEventsTest.php#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/Feature/RecordEventsTest.php"'}

If a save fails its validation, it must send no such event.

:rust[Logins send events too.]:go[Logins send events too.]:php[Logins send Laravel's own events.] This test checks a wrong password:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/login_test.go#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login_test.go"'}

::include[../../php/examples/shop/tests/Samples/FailedLoginTest.php#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/Feature/FailedLoginTest.php"'}

A fake keeps your listeners from running. If you want to see what a listener writes, test it without the fake.

:::rust
For the [activity log](../resources/activity-log.md), use `assert_activity_logged` or `assert_activity_not_logged`.
:::

:::go
For the [activity log](../resources/activity-log.md), use `AssertActivityLogged` or `AssertActivityNotLogged`. If the log is written in the queue, get its job with `AssertActivityQueued`.
:::

:::php
For the [activity log](../resources/activity-log.md), use `assertActivityLogged` or `assertActivityNotLogged`.
:::

## Testing notifications

### Checking the bell

This test checks a notification that waits [behind the bell](../panels/notifications.md):

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/database-13]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/database/tests/stock_test.go#panels/notifications/database-13]{meta='title="tests/stock_test.go"'}

::include[../../php/examples/shop/tests/Samples/SoldOutTest.php#panels/notifications/database-13]{meta='title="tests/Feature/SoldOutTest.php"'}

To check that a user received nothing, use :rust[`assert_database_notification_not_sent`]:go[`AssertDatabaseNotificationNotSent`]:php[`assertDatabaseNotificationNotSent`].

### Checking a live message

A live message goes straight to the open page. Fake the broadcasts to catch it:

::include[../../rust/examples/shop/docs/panels/tests/samples/notifications.rs#panels/notifications/broadcast-6]{meta='title="tests/stock.rs"'}

::include[../../go/examples/shop/docs/panels/notifications/broadcast/tests/stock_test.go#panels/notifications/broadcast-6]{meta='title="tests/stock_test.go"'}

::include[../../php/examples/shop/tests/Samples/LiveSoldOutTest.php#panels/notifications/broadcast-6]{meta='title="tests/Feature/LiveSoldOutTest.php"'}

If your lists [update themselves](../panels/realtime.md), check the message about a record with :rust[`assert_record_broadcast`]:go[`AssertRecordBroadcast`]:php[`assertRecordBroadcast`, after `Event::fake([RecordsChanged::class])`].

### Testing comments and shared editing

The page about [collaboration](../panels/collaboration.md#testing) has a test of a comment. Here are the helpers for the rest.

:::rust
Write a comment with `MessageInput::new`. To answer another comment, add `reply_to` with its ID. To name a colleague, add `mention`. For somebody who may not be named, send their key with `mention_key`.

Then send it, or read what others wrote:

- For a record, use `post_message` and `discussion`.
- For a page, use `post_page_message` and `page_discussion`.
- For the list of people a comment may name, use `mention_candidates`.

The answer to a comment lists in `unnotified` the people who can't be told.

After that, check who hears of it:

- Behind the bell, use `assert_discussion_notified`. To check the text too, use `assert_discussion_notified_where`.
- By email, use `assert_discussion_mailed`.
- On the open page, use `assert_discussion_broadcast`.

To check that a user received neither a notification nor an email, use `assert_not_notified` and `assert_discussion_not_mailed`. To deliver the captured notification for real, call `deliver_discussion_notification`.

For a field that several people write in, start its draft with `start_draft`. Read the draft with `collaboration_draft`. Send an edit with `sync_draft`, and check that it reached the others with `assert_draft_synced`. If it must not, use `assert_draft_not_synced`. After a save, the draft must point to the images that were kept. The `assert_attachments_settled` method checks that this update reached the others. It doesn't look at the files, so also check that each image is on its disk.
:::

:::go
Write a comment with `NewMessageInput`. To answer another comment, add `ReplyTo` with its ID. To name a colleague, add `Mention`. For somebody who may not be named, send their key with `MentionKey`.

Then send it, or read what others wrote:

- For a record, use `PostMessage` and `Discussion`.
- For a page, use `PostPageMessage` and `PageDiscussion`.
- For the list of people a comment may name, use `MentionCandidates`.

Read the answers with `ReadDiscussionPosted`, `ReadDiscussionThread` and `ReadMentionCandidates`. The answer to a comment lists in `unnotified` the people who can't be told.

After that, check who hears of it:

- Behind the bell, use `AssertDiscussionNotified`. To check the text too, use `AssertDiscussionNotifiedWhere`.
- By email, use `AssertDiscussionMailed`.
- On the open page, use `AssertDiscussionBroadcast`.

To check that a user received neither a notification nor an email, use `AssertDiscussionNotNotified` and `AssertDiscussionNotMailed`. To deliver the captured notification for real, call `DeliverDiscussionNotification`.

For a field that several people write in, start its draft with `StartDraft`. Read the draft with `CollaborationDraft` and `ReadDraft`. Send an edit with `SyncDraft`, and check that it reached the others with `AssertDraftSynced`. If it must not, use `AssertDraftNotSynced`. After a save, the draft must point to the images that were kept. The `AssertAttachmentsSettled` method checks that this update reached the others. It doesn't look at the files, so also check that each image is on its disk.
:::

:::php
Everything here is a method of the resource's helper, as in `$this->panel()->resource(OrderResource::class)`:

- Send a comment with `postMessage`. It takes the record and the text. Name colleagues in `mentions`, and answer another comment with its ID in `replyTo`.
- Read what others wrote with `discussion`.
- Read the shared draft of a field with `draft`.
- Send an edit of it with `syncDraft`, which takes the bytes of a [Yjs](https://yjs.dev) update. Add `isInitial: true` to start the draft.

Each returns the response, so check it with `assertCreated`, `assertForbidden` or `assertJsonPath`. The answer to a comment lists in `unnotified` the people who can't be told.

For the discussion of a page, send the request to the page's address, followed by `/discussion`.

Fake the bus to check who hears of a comment. Use `assertDiscussionDelivered` with the user and the `DiscussionReason`, or `assertDiscussionNotDelivered` with the user. Without the fake, the message is behind their bell when the request ends, and `Mail::fake()` catches a `DiscussionEmail`.
:::

## Testing accounts [#accounts]

### Testing a guest

Without a user, the panel sends the request to the login page:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/guests_test.go#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests_test.go"'}

::include[../../php/examples/shop/tests/Samples/GuestTest.php#test-and-deploy/test-actions/accounts-2]{meta='title="tests/Feature/GuestTest.php"'}

### Skipping the second step

If a user logs in with [a second step](../users/multi-factor-authentication.md), a test may start after it:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/orders_test.go#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/SecondStepPassedTest.php#test-and-deploy/test-actions/accounts-1]{meta='title="tests/Feature/OrdersTest.php"'}

### Answering the second step

To test the second step itself, :rust[log in with the password and keep the cookies.]:go[log in with the password and keep the cookies.]:php[log in with the password. The test keeps the session.] This user receives a code by email:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/login_test.go"'}

::include[../../php/examples/shop/tests/Samples/EmailedCodeTest.php#users-and-access/mfa/6]{meta='title="tests/Feature/LoginTest.php"'}

For a code from an app, use :rust[`app_authentication_code`]:go[`AppAuthenticationCode`]:php[`appAuthenticationCode`]. A recovery code goes in `recovery_code` instead of `code`. A wrong code answers `422`, and the user may try again.

:::rust
If you wrote a second step of your own, test the pages around it with a fake. Create one with `FakeMultiFactorAuthenticationProvider::new` and an ID such as `sms`, and add it to the panel of your test. It works like this:

- It accepts the code `123456`, unless you set another with `code`.
- It asks only the users that you pass to `enable`.
- After the login, check that a code was sent with `assert_prepared_for`. After the right code, use `assert_verified_for`.
- If no code must be sent, such as after a wrong password, use `assert_nothing_prepared`.
:::

:::go
If you wrote a second step of your own, test the pages around it with a fake. Create one with `NewFakeMultiFactorAuthenticationProvider` and an ID such as `sms`, and add it to the panel of your test. It works like this:

- It accepts the code `123456`, unless you set another with `Code`.
- It asks only the users that you pass to `Enable`.
- After the login, check that a code was sent with `AssertPreparedFor`. After the right code, use `AssertVerifiedFor`.
- If no code must be sent, such as after a wrong password, use `AssertNothingPrepared`.
:::

:::php
If you wrote a second step of your own, bind a class of your test in its place, which accepts a code that you know. Use `$this->app->bind(KeyFobs::class, FakeKeyFobs::class)`.
:::

### Logging in with a passkey

A fake passkey stands in for the user's device. This user adds it on the profile page, then logs in with it:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#testing/actions-and-accounts/passkey]{meta='title="tests/passkeys.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/passkeys_test.go#testing/actions-and-accounts/passkey]{meta='title="tests/passkeys_test.go"'}

::include[../../php/examples/shop/tests/Samples/PasskeyTest.php#testing/actions-and-accounts/passkey]{meta='title="tests/Feature/PasskeyTest.php"'}

:::rust
The `FakeAuthenticator` needs the `testing` feature of Halogen in your development dependencies. It also needs `passkeys`, which is on unless you turned off the default features.
:::

:rust[The number counts how often the passkey was used, so raise it with each login.]:go[The number counts how often the passkey was used, so raise it with each login.]:php[The fake counts its own logins.] The fake answers for the address in `APP_URL`. To use the same passkey in several tests, give it an ID with :rust[`with_id`]:go[`NewFakeAuthenticatorWithID`]:php[`new FakeAuthenticator`].

### Confirming a password

Some pages [ask for the password again](../users/profile.md). Until they have it, a visit is sent to the password page with `303`, and a request from a script answers `423`. This test gives the password:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/password-confirmation-3]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/password_test.go#users-and-access/profile/password-confirmation-3]{meta='title="tests/password_test.go"'}

::include[../../php/examples/shop/tests/Samples/ConfirmPasswordTest.php#users-and-access/profile/password-confirmation-3]{meta='title="tests/Feature/ConfirmPasswordTest.php"'}

:rust[To start after this step, use `with_password_confirmed`.]:go[To start after this step, use `WithPasswordConfirmed`.]:php[To test what comes after this step, send the password first, as here. The rest of the test then counts as confirmed.]

### Changing an email address

When a user changes their address, it waits until they open a link. The old address receives another link, which takes the change back. This test opens both:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#testing/actions-and-accounts/email-change]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/email_change_test.go#testing/actions-and-accounts/email-change]{meta='title="tests/profile_test.go"'}

::include[../../php/examples/shop/tests/Samples/RevertedAddressTest.php#testing/actions-and-accounts/email-change]{meta='title="tests/Feature/RevertedAddressTest.php"'}

:::go
To confirm the address of somebody who just registered, use `VerificationLink`.
:::

:::php
Halogen sends both links to an address rather than to a user, so look for them with `Notification::assertSentOnDemand`.
:::

### Deleting an account and revoking tokens

A profile may let users [delete their account](../users/profile.md#delete-the-account):rust[ or manage their [access tokens](../ai-and-api/access-tokens.md)]:go[ or manage their [access tokens](../ai-and-api/access-tokens.md)]. :rust[Read these sections of the page with `account_deletion` and `ai_access`. Each is `None` when the page doesn't show it.]:go[Read the tokens and apps on the page with `ReadAIAccess`. The section that deletes the account is in `accountDeletion`, which you may read with `AssertProp`.]:php[The section is in the `accountDeletion` property of the page, which you may read with `inertiaProps`. It has a `denial` when the user may not. To delete the account, confirm the password, then send a `DELETE` request to the profile's address.]

### Acting as another user

An admin may [act as another user](../users/impersonation.md). Test that they can stop, and that the event names both people:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/team.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="tests/team_test.go"'}

::include[../../php/examples/shop/tests/Samples/ImpersonationTest.php#users-and-access/impersonation/4]{meta='title="tests/Feature/ImpersonationTest.php"'}

:::rust
To test the start as well, run the action and open the address from `impersonation_url`. Then check the page with `assert_impersonated_by`. To start as the other user at once, add `impersonated_by` to the request.
:::

:::go
To start as the other user at once, use `ImpersonatedBy`.
:::

:::php
The action answers with a signed link, which the browser opens next. Open it as the sample does.
:::

## Testing tenants [#tenancy]

If your panel has [tenants](../users/tenancy.md), prove that one store never reaches the records of another. :rust[Give this check a user of one store, and an order of another store:]:go[Give this check a user of one store, and an order of another store:]:php[Give this check a user of the store Home, and a coupon of the store Audio:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/tenancy.rs#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/support/tenancy.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tenancy/tests/tenancy.go#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/tenancy.go"'}

::include[../../php/examples/shop/tests/Samples/StoresTest.php#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/Feature/StoresTest.php"'}

:::rust
It opens the list and the pages of the order, and tries to save, delete, upload, export and search. It also looks for the order in the choices of selects and in relation managers. After that, the order must be as it was. The helper doesn't run your own actions, so test each of those with an order of another store.

Then test a save with `assert_tenant_owns`. You give it two kinds of forms:

- One that names the other store as the owner. The record must still belong to the user's store.
- One for each related record of the other store that somebody might choose. The form must refuse it and save nothing.

To run your own query as a store, use `scope` after `tenant(&store)`. A queued job must also run in the store that queued it, so test one.
:::

:::go
It opens the list and the pages of the order, and tries to save, delete, upload, export and search. It also looks for the order in the choices of selects and in relation managers. After that, the order must be as it was. The helper doesn't run your own actions, so test each of those with an order of another store.

For records in a [store of your own](../resources/custom-data-sources.md), use `AssertStoreTenantIsolation`. It takes a `StoredRecords`, a type that you write with two methods. `Stored` returns a record by its key, and `StoredCount` returns how many there are. Both must read the records of every tenant.

Then test a save with `AssertTenantOwns`. You give it two kinds of forms:

- One that names the other store as the owner. The record must still belong to the user's store.
- One for each related record of the other store that somebody might choose. The form must refuse it and save nothing.

To run your own query as a store, use `InTenant`. A queued job must also run in the store that queued it, so test one.
:::

:::php
It opens the lists and the pages of the coupon, and tries to save, delete, upload, export and search. It runs each action on the coupon too, and looks for it in the choices of selects and in relation managers. After that, the coupon must be as it was.

Then test a save with `assertTenantOwns`. You give it two kinds of forms:

- One that names the other store as the owner. The record must still belong to the user's store.
- As its second argument, one for each related record of the other store that somebody might choose. The form must refuse it and save nothing.

To run your own query as a store, use `CurrentTenant::run`. A queued job must also run in the store that queued it, so test one.
:::

If a store [has to pay](../users/tenant-domains-and-billing.md) first, the browser goes to the billing page with `303`. A client that asks for JSON receives `402`.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Record action | `call_action` | `CallAction`, `CallActionAsShown` | `callAction` | Run an action on a record. |
| Bulk action | `call_bulk_action`, `call_bulk_collection_action`, `call_bulk_action_on_matching`, `call_bulk_action_on_matching_except` | `CallBulkAction` | `callBulkAction`, `callBulkActionOnMatching` | Run an action on many records. |
| Other places | `call_resource_action`, `call_page_action` | `CallResourceAction` | `callResourceAction` | Run an action without a record. |
| Form of an action | `action_modal`, `footer_action_modal`, `call_footer_action` | `ActionModal`, `FooterActionModal`, `CallFooterAction` | The address | Read an action's form, or run the one in its footer. |
| Action in a form | `call_form_action`, `call_page_form_action` | `FormAction` | The address | Run an action beside a field. |
| Button on a row | `assert_record_action_visible`, `assert_record_action_hidden`, `assert_record_action_enabled`, `assert_record_action_disabled`, `assert_record_action_has_url` | `AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled`, `AssertRecordActionHasURL`, `RecordActionState` | `assertRecordActionVisible`, `assertRecordActionHidden`, `assertRecordActionEnabled`, `assertRecordActionDisabled`, `assertRecordActionHasUrl` | Check a button on a record. |
| Button above rows | `assert_bulk_action_visible`, `assert_bulk_action_hidden` | `AssertBulkActionVisible`, `AssertBulkActionHidden`, `AssertBulkActionAllowed`, `AssertBulkActionNotAllowed` | `assertBulkActionVisible`, `assertBulkActionHidden`, `assertBulkActionAllowed`, `assertBulkActionNotAllowed` | Check a bulk action. |
| Button in a header | `assert_header_action_visible`, `assert_header_action_hidden`, `assert_page_action_visible`, `assert_page_action_hidden`, `assert_page_action_enabled`, `assert_page_action_disabled` | `AssertHeaderActionVisible`, `AssertHeaderActionHidden`, `AssertPageActionVisible`, `AssertPageActionHidden`, `AssertPageActionEnabled`, `AssertPageActionDisabled` | `assertHeaderActionVisible`, `assertHeaderActionHidden`, `assertPageActionVisible`, `assertPageActionHidden`, `assertPageActionEnabled`, `assertPageActionDisabled` | Check a button in a header. |
| Look of a button | `assert_action_has_label`, `assert_action_has_color` | `AssertActionHasLabel` | | Check the label or the color. |
| Message | `assert_notified`, `assert_notification`, `assert_not_notified`, `assert_partial` | `AssertNotified`, `AssertNotification`, `AssertNotNotified`, `Toasts` | `assertNotified`, `assertNotNotified`, `assertSaved` | Check the message after a request. |
| Stopped action | `assert_action_halted` | `AssertActionHalted` | | Check that the action stopped. |
| Undo | `undo_url`, `undo`, `forget_undo`, `toast_action_url`, `assert_no_toast_action` | `UndoURL`, `ToastActionURL`, `AssertNoToastAction` | `undoUrl`, `toastActionUrl`, `assertNoToastAction` | Test the buttons in a message. |
| Queued action | `assert_action_queued`, `assert_bulk_batch`, `queued_run`, `queued_page_run`, `queued_relation_manager_run` | `AssertActionQueued`, `AssertBulkBatch`, `QueuedRun`, `QueuedRelationManagerRun`, `QueuedRunFinish`, `RunBatchFinally`, `AssertQueuedOutcome` | `assertActionQueued` | Run an action's jobs in the test. |
| Events | `assert_write_event`, `assert_security_event` | `AssertWriteEvent`, `AssertActionEvent`, `AssertSecurityEvent` | `Event::assertDispatched` | Check an event. |
| Activity log | `assert_activity_logged`, `assert_activity_not_logged` | `AssertActivityLogged`, `AssertActivityNotLogged`, `AssertActivityQueued` | `assertActivityLogged`, `assertActivityNotLogged` | Check the log of a record. |
| Bell | `assert_database_notification_sent`, `assert_database_notification_not_sent` | `AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` | `assertDatabaseNotificationSent`, `assertDatabaseNotificationNotSent` | Check a stored notification. |
| Live message | `assert_notification_broadcast`, `assert_record_broadcast` | `AssertNotificationBroadcast`, `AssertRecordBroadcast` | `assertNotificationBroadcast`, `assertRecordBroadcast` | Check a broadcast. |
| Write a comment | `MessageInput`, `reply_to`, `mention`, `mention_key` | `NewMessageInput`, `ReplyTo`, `Mention`, `MentionKey` | `mentions`, `replyTo` | Build a comment. |
| Send and read comments | `post_message`, `discussion`, `post_page_message`, `page_discussion`, `mention_candidates` | `PostMessage`, `Discussion`, `PostPageMessage`, `PageDiscussion`, `MentionCandidates`, `ReadDiscussionPosted`, `ReadDiscussionThread`, `ReadMentionCandidates` | `postMessage`, `discussion` | Use the discussion of a record or a page. |
| Who hears of a comment | `assert_discussion_notified`, `assert_discussion_notified_where`, `assert_not_notified`, `assert_discussion_mailed`, `assert_discussion_not_mailed`, `assert_discussion_broadcast`, `deliver_discussion_notification` | `AssertDiscussionNotified`, `AssertDiscussionNotifiedWhere`, `AssertDiscussionNotNotified`, `AssertDiscussionMailed`, `AssertDiscussionNotMailed`, `AssertDiscussionBroadcast`, `DeliverDiscussionNotification` | `assertDiscussionDelivered`, `assertDiscussionNotDelivered` | Check who is told, and how. |
| Shared editing | `start_draft`, `collaboration_draft`, `sync_draft`, `assert_draft_synced`, `assert_draft_not_synced`, `assert_attachments_settled` | `StartDraft`, `CollaborationDraft`, `ReadDraft`, `SyncDraft`, `AssertDraftSynced`, `AssertDraftNotSynced`, `AssertAttachmentsSettled` | `draft`, `syncDraft` | Test a draft that several people write. |
| Second step | `acting_as_past_challenge`, `app_authentication_code`, `email_authentication_code`, `FakeMultiFactorAuthenticationProvider` | `WithMultiFactorChallengePassed`, `AppAuthenticationCode`, `EmailAuthenticationCode`, `NewFakeMultiFactorAuthenticationProvider` | `withSecondFactorPassed`, `appAuthenticationCode` | Skip or answer the second step. |
| Fake second step | `code`, `enable`, `assert_prepared_for`, `assert_verified_for`, `assert_nothing_prepared` | `Code`, `Enable`, `AssertPreparedFor`, `AssertVerifiedFor`, `AssertNothingPrepared` | | Set up the fake, and check what it was asked. |
| Passkey | `FakeAuthenticator` | `NewFakeAuthenticator`, `NewFakeAuthenticatorWithID` | `FakeAuthenticator` | Stand in for a passkey. |
| Password | `with_password_confirmed` | `WithPasswordConfirmed`, `ConfirmPassword` | | Skip or answer the password question. |
| Email links | `email_change_verification_url`, `email_change_revert_url` | `EmailChangeLinks`, `VerificationLink` | `EmailChangeLink`, `EmailChangeNotice` | Read a link from an email. |
| Parts of a profile | `account_deletion`, `ai_access` | `ReadAIAccess` | | Read the account and token sections of a page. |
| Acting as a user | `impersonated_by`, `impersonation_url`, `assert_impersonated_by`, `assert_not_impersonating` | `ImpersonatedBy`, `ImpersonationURL`, `AssertImpersonating`, `AssertNotImpersonating` | | Test an admin who acts as another user. |
| Tenants | `assert_tenant_isolation`, `assert_tenant_owns`, `scope` | `AssertTenantIsolation`, `AssertStoreTenantIsolation`, `AssertTenantOwns`, `InTenant` | `assertTenantIsolation`, `assertTenantOwns`, `CurrentTenant::run` | Keep the stores apart. |
