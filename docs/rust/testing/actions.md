---
title: Test actions
description: Run typed actions and inspect their records, modals, notifications and queued work.
type: how-to
related:
  - testing/index
  - testing/forms
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Choose a [registered action](../../actions/index.md) and the page where the user runs it. In your [test application](set-up.md), check whether the page offers the action, what happens when the user runs it and what reaches storage.

## Run a record action

Import `MarkAsShipped` from `app::admin::actions`. Pass the order number and the action's empty input `()` to `call_action::<OrderResource, MarkAsShipped>`. The test's order, `87101`, has a number that no seeded order has, since the seed numbers them `10001` through `10320`.

::include[../../../rust/examples/shop/docs/testing/tests/samples/actions.rs#testing/actions/1]{meta='title="tests/mark_as_shipped.rs"'}

Follow the redirect to check the toast. Fetch the order by ID to check its status and shipment time. Try shipping it again as the same staff member and expect `403`.

Rust checks the action kind, the resource and the input's type. An unregistered action at that location or a record outside the scope returns `404`.

## Check what the page offers

Create a pending order and a delivered one. The test opens the list as staff and checks the shipping and delete triggers on individual rows. It also checks the bulk shipping action's visibility and label.

::include[../../../rust/examples/shop/docs/testing/tests/samples/actions.rs#testing/actions/2]{meta='title="tests/mark_as_shipped.rs"'}

Make sure both orders appear on the page you request. Shop sorts by placement time, newest first. The factory picks dates across the last 30 days. With a populated seed, control the placement times or narrow the query before calling `index`.

Use `assert_record_action_disabled::<A>(key, tooltip)` or `assert_page_action_disabled::<A>(tooltip)` to check why a trigger is disabled. Check the enabled page trigger with `assert_page_action_enabled::<A>()`. Label and color assertions look inside groups. Match labels in the request's locale and check the destination of a URL action.

## Run a bulk action

Give `MarkSelectedAsShipped` both order numbers. The action decides which orders qualify. Check the warning, whose body names the order that stayed and why. Read the pending order again to check its status.

::include[../../../rust/examples/shop/docs/testing/tests/samples/actions.rs#testing/actions/3]{meta='title="tests/mark_as_shipped.rs"'}

Use `assert_notified()` when the counts in the title are enough, and `assert_partial()` for any mix of successes and refusals. Matching-selection helpers apply the search, filters and tab and skip deselected keys. For a single run over the entire selection, call `call_bulk_collection_action`.

## Run an action from a header, a page or a form

| Where the user runs the action | Helper |
|---|---|
| Resource header or toolbar | `call_resource_action` |
| Page header | `call_page_action` |
| Resource form | `call_form_action` |
| Page form | `call_page_form_action` |

Pass `FormData` to a form action. For Edit use `record(key)`. Send it as the user with `acting_as`, or with `acting_as_past_challenge` on a panel that asks for a second factor. Inspect the patch with `assert_set` and `assert_not_set`. Check any toast or redirect. The user still needs to save the form.

Expect `403` for a disabled or denied action, `404` for a missing action and `429` for a rate limit.

## Open an action's modal

A modal reads what it shows of its record as JSON while it opens. Call `action_modal::<R, A>(key)` and read the answer with `assert_action_modal()`, which returns the heading, the description, the content, the `fill` of the fields and the `footer_actions`. Try the same request as a denied user and expect `403`.

To open a footer action, pass the parent's input to `footer_action_modal::<R, A, F>(key, parent)`, even if incomplete: invalid input answers `422` with its fields' errors. Execute it with `call_footer_action::<R, A, F>(key, input)`. The footer action has its own authorization at the parent's endpoint. For a file field in the modal, [upload with `action_upload`](forms.md#upload-a-file) and put the token in the input.

## Test a halted run

Use `assert_action_halted()` and check the danger toast. A client error from the handler rolls back its writes. Read the record again to verify the rollback. A danger result or rate limit can also leave the modal open with its input.

## Test a redirect or a download

Check a local destination with `assert_redirect_to`. For an external Inertia redirect, check `409` and `X-Inertia-Location`. For a signed download, follow the link, verify the filename and try the link again. The second visit should fail.

## Undo a run

Let listeners record the original run before installing an event fake. Read `undo_url()` and call `undo(&url)` as the same user. Check that only records whose versions still match revert.

Check for `404` on reuse, as a different user, after ten minutes and after `forget_undo`. For a reversal offered on a toast, use `toast_action_url("restore")`. Check `assert_no_toast_action` for a role without access.

## Send the record as the user saw it

For an action with `requires_version`, take the token from the list's `recordActions` or Edit's `record.version`. Change the record. Send `versions([(key, version)])` with the action. Verify that the stale submission leaves the record alone and that a bulk run continues with the remaining records.

## Test a queued action

Keep a `queue::fake()` handle alive. Check `assert_action_queued::<A>()` and count jobs with `assert_bulk_batch(n)`. Each bulk job takes up to 100 records. A record action, an `atomic` bulk action and a collection action take one job each.

Retrieve the jobs and callback with `queued_run`. Change access before `app.job` runs to check authorization in the restored panel and tenant. Finish with `app.callback(...).finally()`. For a synchronous queue without a fake, inspect the records and completion notices after the request.

## Validate an action's input without running it

Turn the run into a Precognition request with `precognitive()`, or with `precognitive_only([ChangeCustomerInput::customer_id])` for the fields of one step. Check it with `assert_successful_precognition()`, or with `assert_precognition_invalid([ChangeCustomerInput::customer_id])`, which names the same keys of the action's input. Neither request changes the record or dispatches an event.

## Open an action from a link

Build `action_url::<A>(&key)` inside the panel's scope. Follow it, and read the modal that it opens with `action_modal`. A denied action answers `403` and opens nothing.

## Run one action in several panels

Select the panel before building each request. Test the policy, locale and registration for each panel separately. Check for `404` where the action is absent.

## See also

- **How-to** [Write an action](../../actions/index.md#write-an-action)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Test forms](forms.md)
- **Reference** [Testing helpers and assertions](reference.md)
