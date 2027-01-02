---
title: Testing Actions & Accounts
description: Test what your actions change, the events they send, how users log in and what each store may see.
---

## Introduction

An action changes your data with one click. Test what it changes, and test who may run it. This page also covers events, notifications, logins and tenants.

This test ships an order, then checks the message and the order. After that, it tries to ship the same order again:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/mark_as_shipped_test.go#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipOnceTest.php#test-and-deploy/test-actions/1]{meta='title="tests/Feature/ShipOnceTest.php"'}

The second request must answer `403`, because an order can't ship twice.

## Testing actions

### Checking the button

Compare a record that offers the action with one that doesn't:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/2]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/offers_test.go#test-and-deploy/test-actions/2]{meta='title="tests/offers_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipButtonTest.php#test-and-deploy/test-actions/2]{meta='title="tests/Feature/ShipButtonTest.php"'}

A button may also show but be disabled. Check this with :rust[`assert_record_action_disabled`]:go[`AssertRecordActionDisabled`]:php[`assertRecordActionDisabled`], which also takes the message that explains why. If the button must work, use :rust[`assert_record_action_enabled`]:go[`AssertRecordActionEnabled`]:php[`assertRecordActionEnabled`]. If the action is a link, check its address with :rust[`assert_record_action_has_url`]:go[`AssertRecordActionHasURL`]:php[`assertRecordActionHasUrl`].

Buttons in other places have their own checks:

- In the header of a resource, use :rust[`assert_header_action_visible`]:go[`AssertHeaderActionVisible`]:php[`assertHeaderActionVisible`] or :rust[`assert_header_action_hidden`]:go[`AssertHeaderActionHidden`]:php[`assertHeaderActionHidden`].
- In the header of a page or a dashboard, use :rust[`assert_page_action_visible`]:go[`AssertPageActionVisible`]:php[`assertPageActionVisible`] or :rust[`assert_page_action_hidden`]:go[`AssertPageActionHidden`]:php[`assertPageActionHidden`]. To check whether the button works, use :rust[`assert_page_action_enabled`]:go[`AssertPageActionEnabled`]:php[`assertPageActionEnabled`] or :rust[`assert_page_action_disabled`]:go[`AssertPageActionDisabled`]:php[`assertPageActionDisabled`].
- Above the selected rows, use :rust[`assert_bulk_action_visible`]:go[`AssertBulkActionVisible`]:php[`assertBulkActionVisible`] or :rust[`assert_bulk_action_hidden`]:go[`AssertBulkActionHidden`]:php[`assertBulkActionHidden`].:go[ For a single row, use `AssertBulkActionAllowed` or `AssertBulkActionNotAllowed`.]:php[ For a single row, use `assertBulkActionAllowed` or `assertBulkActionNotAllowed`.]

:::go
Each of them takes the action's name, such as `mark-as-shipped`. An assertion that an action is hidden also fails for a name that no part of the panel has, so a renamed action can't leave a test that checks nothing.
:::

:::php
Each of them takes the action's class or its name. An assertion that an action is hidden also fails for a name that no part of the panel has, so a renamed action can't leave a test that checks nothing.
:::

:rust[Check the text of any button with `assert_action_has_label`, and its color with `assert_action_has_color`.]:go[Check the text of any button with `AssertActionHasLabel`. To read everything about a button on a row, use `RecordActionState`.]:php[Check the text of any button with `assertActionHasLabel`, and its color with `assertActionHasColor`.]

### Running an action on many records

Select one record that the action accepts and one that it skips. Check both records, and the message that counts them:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/mod.rs#test-and-deploy/test-actions/3]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/bulk_test.go#test-and-deploy/test-actions/3]{meta='title="tests/bulk_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShipSelectedTest.php#test-and-deploy/test-actions/3]{meta='title="tests/Feature/ShipSelectedTest.php"'}

:::rust
To run the action on every row that the list matches, use `call_bulk_action_on_matching`. To leave a few rows out, use `call_bulk_action_on_matching_except`. If your action takes the whole selection at once, use `call_bulk_collection_action`.

If you only want to check that some records were skipped, use `assert_partial` on the page.
:::

:::php
To run the action on every row that the list matches, use `callBulkActionOnMatching`. To leave a few rows out, name them in `except`.
:::

### Running an action from another place

If an action runs without a record, use :rust[`call_resource_action`]:go[`CallResourceAction`]:php[`callResourceAction`]. :rust[For an action in the header of a page, use `call_page_action`.]:go[For an action in the header of a page, use `CallAction` with the page's address.]:php[For an action in the header of a page, use `callPageAction` on `$this->panel()`. It takes the class of the page first.]

:::php
If your test names the class of an action that isn't on the resource or the page, it stops with a message that says where to add it.
:::

:::rust
Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `versions`. Without it, the test runs the action over any version.
:::

:::go
Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `CallActionAsShown`. `CallAction` runs the action over any version.
:::

:::php
Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `version`. Without it, the test runs the action over any version.
:::

### Testing an action with a form

Read what the form starts with. Then send a wrong value, and a right one after it:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/modal]{meta='title="tests/restock.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/products/tests/restock_test.go#testing/actions-and-accounts/modal]{meta='title="tests/restock_test.go"'}

::include[../../php/examples/shop/tests/Samples/RestockTest.php#testing/actions-and-accounts/modal]{meta='title="tests/Feature/RestockTest.php"'}

:::go
This form starts empty, so `Fill` holds no quantity.
:::

:::php
This form starts empty, so `fill` holds no quantity. You may name an action by its class, or by its name as this test does.
:::

:::rust
A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `footer_action_modal`, which takes the values of the first form. Run it with `call_footer_action`.
:::

:::go
A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `FooterActionModal`, which takes the values of the first form. Run it with `CallFooterAction`.
:::

:::php
A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `footerActionModal`, which takes the values of the first form. Run it with `callFooterAction`.
:::

### Testing an action inside a form

An action beside a field changes the open form and saves nothing. This one fills in the country of the chosen customer:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/form-action]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/form_action_test.go#testing/actions-and-accounts/form-action]{meta='title="tests/form_action_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerCountryTest.php#testing/actions-and-accounts/form-action]{meta='title="tests/Feature/CustomerCountryTest.php"'}

To run it on the Edit form, :rust[add `record` with the key]:go[add `Record` with the key]:php[add `record` with the record]. :rust[For the form of a page, use `call_page_form_action`.]:php[For the form of a page, use `callPageFormAction`.]:go[You may also check its message with `AssertNotification`, and the page that opens next with `AssertRedirect`.]

If the action [asks for input](../forms/form-actions.md#asking-for-input), :rust[give it with `input`, as `FormData` of the action's `Input`]:go[give it with `Input`, by field]:php[pass it as `input`].

### Checking the result

Most actions end with a message. Use one of these checks:

:::rust
- `assert_notified` checks the status, such as success or danger, and the title.
- `assert_notification` checks the whole message, with its text, color and buttons.
- `assert_not_notified` checks that there is no message.
- `assert_action_halted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

If the action sends the user to another page, check the address. A download answers `409`, with the file's address in the `X-Inertia-Location` header.
:::

:::go
- `AssertNotified` checks the status, such as success or danger, and the title.
- `AssertNotification` checks the whole message, with its text, color and buttons.
- `AssertNotNotified` checks that there is no message.
- `AssertActionHalted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

To read every message of a page, use `Toasts`. If the action sends the user to another page, check the address. A download answers `409`, with the file's address in the `X-Inertia-Location` header.
:::

:::php
- `assertNotified` checks the status, such as `Status::Success` or `Status::Danger`, and the title.
- `assertNotification` checks the whole message, with its text, color and buttons.
- `assertNotNotified` checks that there is no message.
- `assertSaved` checks that the action went through. It fails after a danger message or a wrong value.
- `assertActionHalted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

If the action sends the user to another page, check the address with `assertRedirect`. A download answers `409`, with the file's address in the `X-Inertia-Location` header.
:::

### Testing Undo

If your action [can be undone](../actions/results-and-undo.md), get the address of the button with :rust[`undo_url`]:go[`UndoURL`]:php[`undoUrl`]. :rust[Call `undo` with this address as the same user, and check the record.]:go[Send a `POST` to this address as the same user, and check the record.]:php[Send a `POST` to this address as the same user, and check the record.]

If the user closes the message, the action can't be undone after that. :rust[Test this with `forget_undo`.]:go[Test this with a `DELETE` to the same address.]:php[Test this with a `DELETE` to the same address.]

For any other button in a message, use :rust[`toast_action_url`]:go[`ToastActionURL`]:php[`toastActionUrl`]. Check that a button is missing with :rust[`assert_no_toast_action`]:go[`AssertNoToastAction`]:php[`assertNoToastAction`].

### Testing a queued action

A [queued action](../actions/queued-actions.md) runs later, in the background. The user gets a notification when it ends. :rust[Fake the queue, run the action, then run its jobs yourself:]:go[Fake the queue, run the action, then run its jobs yourself:]:php[Fake the bus to check which jobs wait. Without the fake, the `sync` queue of your tests runs the jobs at once, so you may check the result:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/product_actions.rs#testing/actions-and-accounts/queued-action]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/products/tests/archive_test.go#testing/actions-and-accounts/queued-action]{meta='title="tests/archive_test.go"'}

::include[../../php/examples/shop/tests/Samples/ArchiveProductsTest.php#testing/actions-and-accounts/queued-action]{meta='title="tests/Feature/ArchiveProductsTest.php"'}

A bulk action has one job for every 100 records. It has a single job if it [changes all records or none](../actions/bulk-actions.md#changing-all-records-or-none), or takes the whole selection at once. The notification comes from the last step, after all the jobs.

:::rust
For an action of a page, use `queued_page_run`. For an action of a relation manager, use `queued_relation_manager_run`. The callback of each queues the last step, which `queued_run_finish` returns.
:::

:::go
For an action of a relation manager, use `QueuedRelationManagerRun`. To check a record before the last step, use `AssertQueuedOutcome`.
:::

## Testing events [#events-and-notifications]

Halogen sends [events](../reference/events.md) when somebody saves a record or runs an action. This test checks who made each change, and what they changed:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/customers_test.go#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/RecordEventsTest.php#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/Feature/RecordEventsTest.php"'}

If the values of a save are wrong, Halogen must send no such event.

:rust[Logins send events too.]:go[Logins send events too.]:php[Logins send Laravel's own events.] This test checks a wrong password:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/login_test.go#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login_test.go"'}

::include[../../php/examples/shop/tests/Samples/FailedLoginTest.php#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/Feature/FailedLoginTest.php"'}

Your listeners don't run while the events are faked. To test what a listener writes, leave out the fake.

:::rust
To test a listener alone, create an event with `fixture`. It comes from the panel at `/admin`, and its other fields are empty. Set the ones that your listener reads, then run the listener:

::include[../../rust/examples/shop/docs/reference/tests/samples/events.rs#reference/events/test-a-listener]{meta='title="tests/listeners.rs"'}
:::

:::go
To test a listener alone, call it with an event of your own. Set the fields that it reads, such as `Resource` and `Key`.
:::

:::php
To test a listener alone, create the event yourself and pass it to `handle`.
:::

For the [activity log](../resources/activity-log.md), use :rust[`assert_activity_logged`]:go[`AssertActivityLogged`]:php[`assertActivityLogged`] or :rust[`assert_activity_not_logged`]:go[`AssertActivityNotLogged`]:php[`assertActivityNotLogged`].:go[ If the log is written in the queue, get its job with `AssertActivityQueued`.]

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

The page about [collaboration](../panels/collaboration.md#testing) shows how to test a comment. These helpers cover the rest.

:::rust
Write a comment with `MessageInput::new`. To answer another comment, add `reply_to` with its ID. To name a colleague, add `mention`. To test somebody who may not be named, send their key with `mention_key`.

Then send the comment, or read what others wrote:

- For a record, use `post_message` and `discussion`.
- For a page, use `post_page_message` and `page_discussion`.
- For the people that a comment may name, use `mention_candidates`.

If some of the people you named can't be told, the answer lists them in `unnotified`.

Next, check who hears about the comment:

- Behind the bell, use `assert_discussion_notified`. To check the text too, use `assert_discussion_notified_where`.
- By email, use `assert_discussion_mailed`.
- On the open page, use `assert_discussion_broadcast`.

To check that a user received nothing, use `assert_not_notified` and `assert_discussion_not_mailed`. To deliver a notification that the fake caught, call `deliver_discussion_notification`.

To ask the assistant in the discussion, add `asks_assistant` to the message, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `ask_again` with the answer's ID. If you fake the queue, check it with `assert_assistant_asked`, which takes the key of the record and the user, or with `assert_assistant_not_asked`.

Several people may also write in one field. Test its shared draft like this:

- Start the draft with `start_draft`, and read it with `collaboration_draft`.
- Send an edit with `sync_draft`. Check that it reached the others with `assert_draft_synced`, or that it didn't with `assert_draft_not_synced`.
- After a save, the draft must point to the images that were kept. Check that the others received this change with `assert_attachments_settled`. It doesn't look at the files, so also check that each image is on its disk.
:::

:::go
Write a comment with `NewMessageInput`. To answer another comment, add `ReplyTo` with its ID. To name a colleague, add `Mention`. To test somebody who may not be named, send their key with `MentionKey`.

Then send the comment, or read what others wrote:

- For a record, use `PostMessage` and `Discussion`.
- For a page, use `PostPageMessage` and `PageDiscussion`.
- For the people that a comment may name, use `MentionCandidates`.

Read the answers with `ReadDiscussionPosted`, `ReadDiscussionThread` and `ReadMentionCandidates`. If some of the people you named can't be told, the answer lists them in `unnotified`.

Next, check who hears about the comment:

- Behind the bell, use `AssertDiscussionNotified`. To check the text too, use `AssertDiscussionNotifiedWhere`.
- By email, use `AssertDiscussionMailed`.
- On the open page, use `AssertDiscussionBroadcast`.

To check that a user received nothing, use `AssertDiscussionNotNotified` and `AssertDiscussionNotMailed`. To deliver a notification that the fake caught, call `DeliverDiscussionNotification`.

To ask the assistant in the discussion, add `AsksAssistant` to the message, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `AskAgain` with the answer's ID. If you fake the queue, check it with `AssertAssistantAsked` or `AssertAssistantNotAsked`.

Several people may also write in one field. Test its shared draft like this:

- Start the draft with `StartDraft`, and read it with `CollaborationDraft` and `ReadDraft`.
- Send an edit with `SyncDraft`. Check that it reached the others with `AssertDraftSynced`, or that it didn't with `AssertDraftNotSynced`.
- After a save, the draft must point to the images that were kept. Check that the others received this change with `AssertAttachmentsSettled`. It doesn't look at the files, so also check that each image is on its disk.
:::

:::php
Call these methods on a resource, as in `$this->panel()->resource(OrderResource::class)`:

- Send a comment with `postMessage`, which takes the record and the text. Name colleagues in `mentions`. To answer another comment, pass its ID as `replyTo`.
- Read what others wrote with `discussion`.
- Read the shared draft of a field with `draft`.
- Send an edit of that draft with `syncDraft`, which takes the bytes of a [Yjs](https://yjs.dev) update. To start the draft, add `isInitial: true`.

- Ask the assistant with `postMessage` and `asksAssistant: true`, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `askAgain` with the answer's ID.

Each returns the response, so check it with `assertCreated`, `assertForbidden` or `assertJsonPath`. If some of the people you named can't be told, the answer lists them in `unnotified`.

For the discussion of a page, send the request to the page's address, followed by `/discussion`.

To check who hears about a comment, call `Bus::fake()` first. Then use `assertDiscussionDelivered` with the user and the `DiscussionReason`, or `assertDiscussionNotDelivered` with the user. Without the fake, the notification is already behind the bell when the request ends. To catch the `DiscussionEmail`, use `Mail::fake()`.

`Bus::fake()` also holds back the assistant's answer. Check it with `assertAssistantAsked`, which takes the record and the user, or with `assertAssistantNotAsked`.
:::

## Testing accounts [#accounts]

### Testing a guest

The panel sends a guest to the login page:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/guests_test.go#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests_test.go"'}

::include[../../php/examples/shop/tests/Samples/GuestTest.php#test-and-deploy/test-actions/accounts-2]{meta='title="tests/Feature/GuestTest.php"'}

### Skipping the second step

If a user logs in with [a second step](../users/multi-factor-authentication.md), your test may start after this step:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/orders_test.go#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/SecondStepPassedTest.php#test-and-deploy/test-actions/accounts-1]{meta='title="tests/Feature/OrdersTest.php"'}

### Answering the second step

To test the second step itself, log in with the password first. :rust[Keep the cookies for the next request.]:go[Keep the cookies for the next request.]:php[The test keeps the session for you.] This user receives a code by email:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/login_test.go"'}

::include[../../php/examples/shop/tests/Samples/EmailedCodeTest.php#users-and-access/mfa/6]{meta='title="tests/Feature/LoginTest.php"'}

If the code comes from an app, get it with :rust[`app_authentication_code`]:go[`AppAuthenticationCode`]:php[`appAuthenticationCode`]. A recovery code goes in `recovery_code` instead of `code`. A wrong code answers `422`, and the user may try again.

:::rust
If you wrote a second step of your own, you may use a fake in its place. Create it with `FakeMultiFactorAuthenticationProvider::new` and an ID such as `sms`, then add it to the panel of your test:

- The fake accepts the code `123456`. To use another code, set it with `code`.
- It asks only the users that you pass to `enable`.
- After the login, check that a code was sent with `assert_prepared_for`. After the right code, use `assert_verified_for`.
- If no code must be sent, such as after a wrong password, use `assert_nothing_prepared`.
:::

:::go
If you wrote a second step of your own, you may use a fake in its place. Create it with `NewFakeMultiFactorAuthenticationProvider` and an ID such as `sms`, then add it to the panel of your test:

- The fake accepts the code `123456`. To use another code, set it with `Code`.
- It asks only the users that you pass to `Enable`.
- After the login, check that a code was sent with `AssertPreparedFor`. After the right code, use `AssertVerifiedFor`.
- If no code must be sent, such as after a wrong password, use `AssertNothingPrepared`.
:::

:::php
If you wrote a second step of your own, you may use a fake in its place. Create a `FakeMultiFactorAuthenticationProvider` with an ID such as `sms`. Then bind it in place of the real one, as in `$this->app->instance(KeyFobs::class, $fake)`:

- The fake accepts the code `123456`. To use another code, pass it as `code`.
- It asks only the users that you pass to `enable`.
- After the login, check that a code was sent with `assertPreparedFor`. After the right code, use `assertVerifiedFor`.
- If no code must be sent, such as after a wrong password, use `assertNothingPrepared`.
:::

### Logging in with a passkey

A fake passkey takes the place of the user's device. This user adds the passkey on the profile page, then logs in with it:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#testing/actions-and-accounts/passkey]{meta='title="tests/passkeys.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/passkeys_test.go#testing/actions-and-accounts/passkey]{meta='title="tests/passkeys_test.go"'}

::include[../../php/examples/shop/tests/Samples/PasskeyTest.php#testing/actions-and-accounts/passkey]{meta='title="tests/Feature/PasskeyTest.php"'}

:::rust
Turn on Halogen's `testing` feature in your development dependencies to use `FakeAuthenticator`. It also needs `passkeys`, which is on unless you turned off the default features.
:::

:rust[The number counts how often the passkey was used, so raise it with each login.]:go[The number counts how often the passkey was used, so raise it with each login.]:php[The fake counts its own logins.] The fake answers for the address in :rust[`APP_URL`]:go[`APP_URL`]:php[`app.url`]. If a user adds a second passkey, give it an ID of its own with :rust[`with_id`]:go[`NewFakeAuthenticatorWithID`]:php[`new FakeAuthenticator($id)`].

### Confirming a password

Some pages [ask for the password again](../users/profile.md). Until the user gives it, the server refuses the action: it sends a visit to the password page with `303`, and answers `423` to a request that asks for JSON. This test gives the password. The answer is `201` for a JSON request, as the dialog over an action sends, and a redirect for a form:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/password-confirmation-3]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/password_test.go#users-and-access/profile/password-confirmation-3]{meta='title="tests/password_test.go"'}

::include[../../php/examples/shop/tests/Samples/ConfirmPasswordTest.php#users-and-access/profile/password-confirmation-3]{meta='title="tests/Feature/ConfirmPasswordTest.php"'}

:rust[To start a test after this step, use `with_password_confirmed`.]:go[To start a test after this step, use `WithPasswordConfirmed`.]:php[To start a test after this step, use `withPasswordConfirmed`.]

### Changing an email address

If a user changes their address, the change waits until they open a link. The old address receives another link, which takes the change back. This test opens both links:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#testing/actions-and-accounts/email-change]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/email_change_test.go#testing/actions-and-accounts/email-change]{meta='title="tests/profile_test.go"'}

::include[../../php/examples/shop/tests/Samples/RevertedAddressTest.php#testing/actions-and-accounts/email-change]{meta='title="tests/Feature/RevertedAddressTest.php"'}

:::go
To confirm the address of somebody who just registered, use `VerificationLink`.
:::

:::php
Halogen sends both links to an address instead of a user, so find them with `Notification::assertSentOnDemand`.
:::

### Deleting an account and revoking tokens

A profile may let users [delete their account](../users/profile.md#delete-the-account):rust[ or manage their [access tokens](../ai-and-api/access-tokens.md)]:go[ or manage their [access tokens](../ai-and-api/access-tokens.md)].

:::rust
Read these sections of the page with `account_deletion` and `ai_access`. Each returns `None` if the page doesn't show it.
:::

:::go
Read the tokens and apps on the page with `ReadAIAccess`. The section that deletes the account is in `accountDeletion`, which you may read with `AssertProp`.
:::

:::php
The section is in the page's `accountDeletion` value, which you may read with `inertiaProps`. If the user may not delete the account, it has a `denial`. To delete the account, confirm the password, then send a `DELETE` request to the profile's address.
:::

### Acting as another user

An admin may [act as another user](../users/impersonation.md). Test that the admin can stop, and that the event names both people:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/team.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="tests/team_test.go"'}

::include[../../php/examples/shop/tests/Samples/ImpersonationTest.php#users-and-access/impersonation/4]{meta='title="tests/Feature/ImpersonationTest.php"'}

:::rust
To test the start as well, run the action and open the address that `impersonation_url` returns. Then check the page with `assert_impersonated_by`. To begin a test as the other user, add `impersonated_by` to the request.
:::

:::go
To begin a test as the other user, use `ImpersonatedBy`.
:::

:::php
The action answers with a signed link, which `impersonationUrl` returns. Open this link in your test, as the browser does. To begin a test as the other user, use `impersonatedBy` after `actingAs`. Check who acts with `assertImpersonatedBy` or `assertNotImpersonating`.
:::

## Testing tenants [#tenancy]

If your panel has [tenants](../users/tenancy.md), check that one store never reaches the records of another. :rust[Give this helper a user of one store, and an order of another store:]:go[Give this helper a user of one store, and an order of another store:]:php[Open the panel as the store Home, and give this helper a coupon of the store Audio:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/tenancy.rs#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/support/tenancy.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tenancy/tests/tenancy.go#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/tenancy.go"'}

::include[../../php/examples/shop/tests/Samples/StoresTest.php#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/Feature/StoresTest.php"'}

:::rust
The helper opens the list and the pages of the order. It tries to save, delete, upload and export the order, and searches the panel for it. It also looks for the order in relation managers and in the choices of selects. After that, the order must be as it was.

It doesn't run your own actions, change a cell of the list or reorder it. Test each of these with an order of another store.

Then test a save with `assert_tenant_owns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- One form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `scope` after `tenant(&store)`. A queued job must also run in the store that queued it, so test one.
:::

:::go
The helper opens the list and the pages of the order. It tries to save, delete, upload and export the order, and searches the panel for it. It also looks for the order in relation managers and in the choices of selects. After that, the order must be as it was.

It doesn't run your own actions, change a cell of the list or reorder it. Test each of these with an order of another store.

If the records come from a [store that you wrote](../resources/custom-data-sources.md), use `AssertStoreTenantIsolation`. It takes a `StoredRecords`, a type that you write with two methods. `Stored` returns a record by its key, and `StoredCount` returns how many records there are. Both must read the records of every tenant.

Then test a save with `AssertTenantOwns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- One form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `InTenant`. A queued job must also run in the store that queued it, so test one.
:::

:::php
The helper opens the lists and the pages of the coupon. It tries to save, delete, upload and export the coupon, to change its cells and to reorder it. It also runs each action on the coupon, and looks for it in relation managers and in the choices of selects. After that, the coupon must be as it was.

It also searches the list and the whole panel for the coupon.

Then test a save with `assertTenantOwns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- As its second argument, one form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `CurrentTenant::run`. A queued job must also run in the store that queued it, so test one.
:::

If a store [has to pay](../users/tenant-domains-and-billing.md) first, the panel sends the browser to the billing page with `303`. A request that asks for JSON gets `402`.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Record action | `call_action` | `CallAction`, `CallActionAsShown` | `callAction` | Run an action on a record. |
| Bulk action | `call_bulk_action`, `call_bulk_collection_action`, `call_bulk_action_on_matching`, `call_bulk_action_on_matching_except` | `CallBulkAction` | `callBulkAction`, `callBulkActionOnMatching` | Run an action on many records. |
| Other places | `call_resource_action`, `call_page_action` | `CallResourceAction` | `callResourceAction`, `callPageAction` | Run an action without a record. |
| Form of an action | `action_modal`, `footer_action_modal`, `call_footer_action` | `ActionModal`, `FooterActionModal`, `CallFooterAction` | `actionModal`, `footerActionModal`, `callFooterAction` | Read an action's form, or run the one in its footer. |
| Action in a form | `call_form_action`, `call_page_form_action` | `FormAction` | `callFormAction`, `callPageFormAction` | Run an action beside a field. |
| Button on a row | `assert_record_action_visible`, `assert_record_action_hidden`, `assert_record_action_enabled`, `assert_record_action_disabled`, `assert_record_action_has_url` | `AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled`, `AssertRecordActionHasURL`, `RecordActionState` | `assertRecordActionVisible`, `assertRecordActionHidden`, `assertRecordActionEnabled`, `assertRecordActionDisabled`, `assertRecordActionHasUrl` | Check a button on a record. |
| Button above rows | `assert_bulk_action_visible`, `assert_bulk_action_hidden` | `AssertBulkActionVisible`, `AssertBulkActionHidden`, `AssertBulkActionAllowed`, `AssertBulkActionNotAllowed` | `assertBulkActionVisible`, `assertBulkActionHidden`, `assertBulkActionAllowed`, `assertBulkActionNotAllowed` | Check a bulk action. |
| Button in a header | `assert_header_action_visible`, `assert_header_action_hidden`, `assert_page_action_visible`, `assert_page_action_hidden`, `assert_page_action_enabled`, `assert_page_action_disabled` | `AssertHeaderActionVisible`, `AssertHeaderActionHidden`, `AssertPageActionVisible`, `AssertPageActionHidden`, `AssertPageActionEnabled`, `AssertPageActionDisabled` | `assertHeaderActionVisible`, `assertHeaderActionHidden`, `assertPageActionVisible`, `assertPageActionHidden`, `assertPageActionEnabled`, `assertPageActionDisabled` | Check a button in a header. |
| Look of a button | `assert_action_has_label`, `assert_action_has_color` | `AssertActionHasLabel` | `assertActionHasLabel`, `assertActionHasColor` | Check the label or the color. |
| Message | `assert_notified`, `assert_notification`, `assert_not_notified`, `assert_partial` | `AssertNotified`, `AssertNotification`, `AssertNotNotified`, `Toasts` | `assertNotified`, `assertNotification`, `assertNotNotified`, `assertSaved` | Check the message after a request. |
| Stopped action | `assert_action_halted` | `AssertActionHalted` | `assertActionHalted` | Check that the action stopped. |
| Undo | `undo_url`, `undo`, `forget_undo`, `toast_action_url`, `assert_no_toast_action` | `UndoURL`, `ToastActionURL`, `AssertNoToastAction` | `undoUrl`, `toastActionUrl`, `assertNoToastAction` | Test the buttons in a message. |
| Queued action | `assert_action_queued`, `assert_bulk_batch`, `queued_run`, `queued_page_run`, `queued_relation_manager_run`, `queued_run_finish` | `AssertActionQueued`, `AssertBulkBatch`, `QueuedRun`, `QueuedRelationManagerRun`, `QueuedRunFinish`, `RunBatchFinally`, `AssertQueuedOutcome` | `assertActionQueued` | Run an action's jobs in the test. |
| Events | `assert_write_event`, `assert_security_event` | `AssertWriteEvent`, `AssertActionEvent`, `AssertSecurityEvent` | `Event::assertDispatched` | Check an event. |
| Activity log | `assert_activity_logged`, `assert_activity_not_logged` | `AssertActivityLogged`, `AssertActivityNotLogged`, `AssertActivityQueued` | `assertActivityLogged`, `assertActivityNotLogged` | Check the log of a record. |
| Bell | `assert_database_notification_sent`, `assert_database_notification_not_sent` | `AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` | `assertDatabaseNotificationSent`, `assertDatabaseNotificationNotSent` | Check a stored notification. |
| Live message | `assert_notification_broadcast`, `assert_record_broadcast` | `AssertNotificationBroadcast`, `AssertRecordBroadcast` | `assertNotificationBroadcast`, `assertRecordBroadcast` | Check a broadcast. |
| Write a comment | `MessageInput`, `reply_to`, `mention`, `mention_key` | `NewMessageInput`, `ReplyTo`, `Mention`, `MentionKey` | `mentions`, `replyTo` | Build a comment. |
| Send and read comments | `post_message`, `discussion`, `post_page_message`, `page_discussion`, `mention_candidates` | `PostMessage`, `Discussion`, `PostPageMessage`, `PageDiscussion`, `MentionCandidates`, `ReadDiscussionPosted`, `ReadDiscussionThread`, `ReadMentionCandidates` | `postMessage`, `discussion` | Use the discussion of a record or a page. |
| Who hears of a comment | `assert_discussion_notified`, `assert_discussion_notified_where`, `assert_not_notified`, `assert_discussion_mailed`, `assert_discussion_not_mailed`, `assert_discussion_broadcast`, `deliver_discussion_notification` | `AssertDiscussionNotified`, `AssertDiscussionNotifiedWhere`, `AssertDiscussionNotNotified`, `AssertDiscussionMailed`, `AssertDiscussionNotMailed`, `AssertDiscussionBroadcast`, `DeliverDiscussionNotification` | `assertDiscussionDelivered`, `assertDiscussionNotDelivered` | Check who is told, and how. |
| Ask the assistant in a discussion | `asks_assistant`, `ask_again`, `assert_assistant_asked`, `assert_assistant_not_asked` | `AsksAssistant`, `AskAgain`, `AssertAssistantAsked`, `AssertAssistantNotAsked` | `asksAssistant`, `askAgain`, `assertAssistantAsked`, `assertAssistantNotAsked` | Ask, try again, and check what was queued. |
| Shared editing | `start_draft`, `collaboration_draft`, `sync_draft`, `assert_draft_synced`, `assert_draft_not_synced`, `assert_attachments_settled` | `StartDraft`, `CollaborationDraft`, `ReadDraft`, `SyncDraft`, `AssertDraftSynced`, `AssertDraftNotSynced`, `AssertAttachmentsSettled` | `draft`, `syncDraft` | Test a draft that several people write. |
| Second step | `acting_as_past_challenge`, `app_authentication_code`, `email_authentication_code`, `FakeMultiFactorAuthenticationProvider` | `WithMultiFactorChallengePassed`, `AppAuthenticationCode`, `EmailAuthenticationCode`, `NewFakeMultiFactorAuthenticationProvider` | `withSecondFactorPassed`, `appAuthenticationCode`, `FakeMultiFactorAuthenticationProvider` | Skip or answer the second step. |
| Fake second step | `code`, `enable`, `assert_prepared_for`, `assert_verified_for`, `assert_nothing_prepared` | `Code`, `Enable`, `AssertPreparedFor`, `AssertVerifiedFor`, `AssertNothingPrepared` | `code`, `enable`, `assertPreparedFor`, `assertVerifiedFor`, `assertNothingPrepared` | Set up the fake, and check what it was asked. |
| Passkey | `FakeAuthenticator` | `NewFakeAuthenticator`, `NewFakeAuthenticatorWithID` | `FakeAuthenticator` | Stand in for a passkey. |
| Password | `with_password_confirmed` | `WithPasswordConfirmed`, `ConfirmPassword` | `withPasswordConfirmed` | Skip or answer the password question. |
| Email links | `email_change_verification_url`, `email_change_revert_url` | `EmailChangeLinks`, `VerificationLink` | `EmailChangeLink`, `EmailChangeNotice` | Read a link from an email. |
| Parts of a profile | `account_deletion`, `ai_access` | `ReadAIAccess` | | Read the account and token sections of a page. |
| Acting as a user | `impersonated_by`, `impersonation_url`, `assert_impersonated_by`, `assert_not_impersonating` | `ImpersonatedBy`, `ImpersonationURL`, `AssertImpersonating`, `AssertNotImpersonating` | `impersonatedBy`, `impersonationUrl`, `assertImpersonatedBy`, `assertNotImpersonating` | Test an admin who acts as another user. |
| Tenants | `assert_tenant_isolation`, `assert_tenant_owns`, `scope` | `AssertTenantIsolation`, `AssertStoreTenantIsolation`, `AssertTenantOwns`, `InTenant` | `assertTenantIsolation`, `assertTenantOwns`, `CurrentTenant::run` | Keep the stores apart. |
