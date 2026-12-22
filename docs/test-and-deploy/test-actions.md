---
title: Test actions, accounts and events
description: Exercise an action, inspect its effects and verify sign-in, guest access and tenant isolation.
type: how-to
related:
  - test-and-deploy/set-up-tests
  - test-and-deploy/test-resources
  - actions/queued-actions
  - users-and-access/mfa
  - users-and-access/tenancy
---

Ship an open order as a staff member. Check the notification and the saved status, then repeat the request. The policy should refuse a second shipment.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions.rs#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/mark_as_shipped_test.go#test-and-deploy/test-actions/1]{meta='title="tests/mark_as_shipped_test.go"'}

## Check the trigger and the result

Compare an open order with a shipped one. Check the action's label, visibility and enabled state. For a disabled action, check the tooltip. For a URL action, check the destination.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions.rs#test-and-deploy/test-actions/2]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/offers_test.go#test-and-deploy/test-actions/2]{meta='title="tests/mark_as_shipped_test.go"'}

Include both orders in a bulk selection. Check each record after the run so a skipped order can't pass as a shipment. :rust[Use `call_bulk_collection_action` when the handler takes the whole selection.]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions.rs#test-and-deploy/test-actions/3]{meta='title="tests/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tests/bulk_test.go#test-and-deploy/test-actions/3]{meta='title="tests/mark_as_shipped_test.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| List header | `call_resource_action` | `CallResourceAction` | Runs without a record. |
| Page header | `call_page_action` | `CallAction` | Targets the page. |
| Form | `call_form_action`, `call_page_form_action` | `FormAction` | Returns a patch. Check it before saving. |
| Modal | `action_modal`, `footer_action_modal` | `ActionModal`, `FooterActionModal` | Reads initial values and footer actions. Pass the parent's input to open a child. |
| Footer | `call_footer_action` | `CallFooterAction` | Submits the child action. |
| Halt | `assert_action_halted` | `AssertActionHalted` | Checks that the handler stopped the run. |
| Undo | `undo_url`, `toast_action_url` | `UndoURL`, `ToastActionURL` | Finds the link to post. Send `DELETE` to discard an undo. |

For a redirect, check the destination. For an Inertia download, check `409` and `X-Inertia-Location`. Check for an absent toast action with :rust[`assert_no_toast_action`]:go[`AssertNoToastAction`]. For a versioned action, replay the version the user saw with :rust[`versions`]:go[`CallActionAsShown`]. Validate a single modal field with :rust[`precognitive_only`]:go[`WithPrecognition` and `Precognition-Validate-Only`] and check the errors before running the action.

### Test a queued action

Install :rust[`queue::fake()`]:go[`queuetest.New(client)`] before submitting. Check :rust[`assert_action_queued` and `assert_bulk_batch`]:go[`AssertActionQueued` and `AssertBulkBatch`]. Count jobs, since an atomic selection runs together. Retrieve the run with :rust[`queued_run`]:go[`QueuedRun`], execute the captured jobs and run the final callback. Check the completion notification separately from the initial toast.

:::rust
For a page or relation manager, retrieve the batch with `queued_page_run` or `queued_relation_manager_run`. Execute each job with `app.job` and call `finally` on the callback.
:::

:::go
For a relation manager, use `QueuedRelationManagerRun`. Use `client.Attempt` for each job, `AssertQueuedOutcome` for a record and `RunBatchFinally` for the callback.
:::

## Events and notifications

Use :rust[`event::fake()`]:go[`eventtest.New(client)`] to capture the write and action events. Check the actor, origin, record key and changed values. A validation failure should leave no write event.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/customers_test.go#test-and-deploy/test-actions/events-and-notifications-1]{meta='title="tests/customers_test.go"'}

Check a failed login with :rust[`assert_security_event`]:go[`AssertSecurityEvent`]. Run the real listener in a separate test when you need to inspect what it writes.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/events_and_notifications.rs#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/events-and-notifications/tests/login_test.go#test-and-deploy/test-actions/events-and-notifications-2]{meta='title="tests/login_test.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Inbox | `assert_database_notification_sent`, `assert_database_notification_not_sent` | `AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` | Checks delivery by recipient. |
| Broadcast | `assert_record_broadcast`, `assert_notification_broadcast` | `AssertRecordBroadcast`, `AssertNotificationBroadcast` | Checks a changed record or a live notice. |
| Activity | `assert_activity_logged`, `assert_activity_not_logged` | `AssertActivityLogged`, `AssertActivityNotLogged` | Matches stored entries. |
| Discussion | `reply_to`, `mention` | `ReplyTo`, `Mention` | Targets a reply or mention. Inspect `unnotified` and check mail and broadcasts. |
| Draft | `start_draft`, `sync_draft`, `assert_attachments_settled` | `StartDraft`, `SyncDraft`, `AssertAttachmentsSettled` | Checks shared edits and attachment cleanup. |

For a mention, check :rust[`assert_discussion_notified`, `assert_discussion_mailed` and `assert_discussion_broadcast`]:go[`AssertDiscussionNotified`, `AssertDiscussionMailed` and `AssertDiscussionBroadcast`] on the corresponding fakes. Check whether a draft update reached other editors with :rust[`assert_draft_synced` or `assert_draft_not_synced`]:go[`AssertDraftSynced` or `AssertDraftNotSynced`].

## Accounts

To test a protected page after the challenge, use :rust[`acting_as_past_challenge`]:go[`WithMultiFactorChallengePassed` in `WithContext`].

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/orders_test.go#test-and-deploy/test-actions/accounts-1]{meta='title="tests/orders_test.go"'}

### Answer the challenge

Keep cookies between requests. For the challenge itself, use :rust[`app_authentication_code` or `email_authentication_code`]:go[`AppAuthenticationCode` or `EmailAuthenticationCode`], or submit `recovery_code`. For a passkey, use :rust[`FakeAuthenticator` with `testing` and `passkeys` enabled]:go[`NewFakeAuthenticator`]. Register the credential and answer `passkeyOptions` with the same authenticator and an increasing counter. Match the origin to `APP_URL`. To reuse a credential ID across attempts, use :rust[`FakeAuthenticator::with_id`]:go[`NewFakeAuthenticatorWithID`].

Check a password challenge (`423`), an incorrect answer (`422`) and a successful retry. To start past confirmation, use :rust[`with_password_confirmed`]:go[`WithPasswordConfirmed`].

For impersonation, follow :rust[`impersonation_url` and check `assert_impersonated_by`]:go[`ImpersonationURL` and check `AssertImpersonating`]. End it with `DELETE /admin/impersonation`. For email changes, read both messages with :rust[`email_change_verification_url` and `email_change_revert_url`]:go[`EmailChangeLinks`]. Test each link. After registration, check `auth.user`. Send a separate guest request without the signed-in session.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/accounts.rs#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/accounts/tests/guests_test.go#test-and-deploy/test-actions/accounts-2]{meta='title="tests/guests_test.go"'}

## Tenants [#tenancy]

Give the user membership in one store and create an order in another. Test reads and writes under the first store.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_actions/tenancy.rs#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/support/tenancy.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-actions/tenancy/tests/tenancy.go#test-and-deploy/test-actions/tenancy-1]{meta='title="tests/tenancy.go"'}

On create, submit another store’s key. Use :rust[`assert_tenant_owns`]:go[`AssertTenantOwns`] to verify ownership and check that a related record from that store fails validation. Run application queries under :rust[`tenant(&store).scope`]:go[`InTenant`]. :go[For a record store, pair `AssertStoreTenantIsolation` with `StoredRecords`.] Execute a captured job and verify that it uses the originating store. For an expired subscription, check the browser's `303` redirect to billing and the JSON client's `402` response.
