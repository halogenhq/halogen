---
title: Test actions
description: Exercise actions through HTTP and check their effects.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Choose a [registered action](../../actions/index.md) and the page where its user finds it. In your [test application](set-up.md), check whether the page offers the action, run it, and read the order after the request.

## Run a record action

`halogentest.CallAction(browser, record, name, input)` runs the action named `name` on the record whose page is at `record`, such as `/admin/orders/87101`, with `input` as the modal's values. The client follows the run's redirect back to the page that it came `From`, so the response shows the run's toasts for `AssertNotified`. Then read storage.

An action that the resource doesn't register answers `404`, and so does a record outside the resource's scope. A run that the action's `Authorize` or the policy denies answers `403`.

::include[../../../go/examples/shop/docs/testing/actions/tests/mark_as_shipped_test.go#testing/actions/1]{meta='title="tests/mark_as_shipped_test.go"'}

## Check what the page offers

`halogentest.ReadList(t, page)` reads a list's rows and its selection bar, and `ReadRelationManager` those of a relation manager's table. Both give the same chained assertions, which name a record by its route key:

| Assertion | What it checks |
|---|---|
| `AssertRecordActionVisible(key, name)`, `AssertRecordActionHidden` | Whether the row shows the action |
| `AssertRecordActionEnabled(key, name)`, `AssertRecordActionDisabled(key, name, tooltip)` | Whether the row's trigger runs, and the policy's reason when it doesn't |
| `AssertRecordActionHasURL(key, name, url)` | Where a URL action leads |
| `AssertBulkActionVisible(name)`, `AssertBulkActionHidden` | Whether the selection bar offers the action on a record of the page |
| `AssertBulkActionAllowed(key, name)`, `AssertBulkActionNotAllowed` | Whether one record allows it |
| `AssertHeaderActionVisible(name)`, `AssertHeaderActionHidden` | The table's own header, such as a manager's create and attach |

::include[../../../go/examples/shop/docs/testing/actions/tests/offers_test.go#testing/actions/2]{meta='title="tests/mark_as_shipped_test.go"'}

An Edit or View page shows its record's actions in its header, so its assertions are functions that take the page and no key: `halogentest.AssertRecordActionVisible(t, page, name)`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled(t, page, name, tooltip)` and `AssertRecordActionHasURL(t, page, name, url)`. `AssertHeaderActionVisible` and `AssertHeaderActionHidden` check a resource page's header, whether or not the action runs on a record.

On a schema page, a custom page or a dashboard, use `AssertPageActionVisible`, `AssertPageActionHidden`, `AssertPageActionEnabled` or `AssertPageActionDisabled(t, page, name, tooltip)`. `AssertActionHasLabel` checks the action's text wherever it appears.

## Run a bulk action

`halogentest.CallBulkAction(browser, list, name, keys, input)` runs the selection bar's action on the records whose route keys are `keys`, a `[]any` of IDs or slugs. The page that the run goes back to shows its toast. `AssertNotified(t, page, status, title)` checks the counts in its title. `AssertNotification(t, page, notification)` checks the whole toast, whose body names the records that the run left and why.

Then read the records. The action decides which records it skips: **Mark as shipped** skips a delivered order, rather than the test leaving it out.

::include[../../../go/examples/shop/docs/testing/actions/tests/bulk_test.go#testing/actions/3]{meta='title="tests/mark_as_shipped_test.go"'}

## Run an action from a header, a page or a form

`halogentest.CallResourceAction(browser, list, name, input)` runs an action on no record, from a resource's header or its toolbar. A schema page's or a custom page's header action answers under the page's own path, so `CallAction(browser, page, name, input)` runs it with the page's path in place of a record's.

A form action runs through `halogentest.ResourceAt(list).FormAction(name, state)`, with `Record(key)` for an Edit form. Its `Send` answers the form's changed state without saving, which `AssertSet` checks.

An action that the place doesn't register answers `404`, a denied or disabled run `403`, and a run over the action's rate limit `429`. Fake an external HTTP service with Laravel Go's `httpclienttest`.

## Open an action's modal

`halogentest.ActionModal(t, browser, list, name, key)` reads what the modal of the record action `name` shows of the record whose route key is `key`. `list` is the path of the resource's list or of a relation manager. The read is the modal's own, [`GET {list}/{key}/action-modal`](../../shared/routes.md#record-reads). It returns the modal's heading, description, content and the input that its fields start from, under the run's authorization, so a denied user's read fails the test.

`halogentest.FooterActionModal(t, browser, list, name, footer, key, parent)` returns the response to the same read for a footer action, filled from the parent modal's `parent` input. Invalid input answers `422` with its fields' errors. `CallFooterAction(browser, record, name, footer, input)` runs it at the parent's endpoint, under the footer action's own authorization.

## Test a halted run

`halogentest.AssertActionHalted(t, response)` checks that the run went back with a danger toast, which keeps the modal open with what the user entered. A handler's client error rolls its writes back, and a danger result halts the run too. Read the record again when the rollback matters.

## Test a redirect or a download

`AssertRedirect` checks a local redirect. An action that leads to an external URL answers an Inertia visit with `409` and `X-Inertia-Location`, which the browser opens. A download goes to a signed link that works once, within five minutes, for the user who ran the action. Visit it to run the download, check its file's name, and check that a second visit fails.

## Undo a run

`halogentest.UndoURL(t, response)` reads the undo link of the run's toast. A `POST` to it, as the user who ran the action, restores the records whose versions still match, and a `DELETE` forgets it. The link answers `404` once it's used or forgotten, after ten minutes, and to another user. Install the event fake after the original run, so that the undo's listener receives that run.

`halogentest.ToastActionURL(t, response, name)` reads the URL of a toast's action, such as a reversal's, and `AssertNoToastAction` checks that a role gets none.

## Send the record as the user saw it

An action that requires the record's version compares the version that the page showed with the record's. Take it from the action's state on the page that the user saw. `halogentest.AssertRecordActionVisible(t, page, name)` returns the state in a record page's header, and `halogentest.ReadList(t, page).RecordActionState(key, name)` the state on a row.

Send its `Version` with `halogentest.CallActionAsShown(browser, record, name, version, input)`. A stale version leaves the record unchanged and refuses the run.

## Test a queued action

Under `queuetest.New(client)`, `halogentest.AssertActionQueued(t, queue, slug, action)` finds the batch of a queued run. `AssertBulkBatch(t, queue, jobs)` checks how many jobs a bulk run queued, since each job of a bulk run holds at most 100 records. `AssertQueuedOutcome(t, ctx, batch, key, want)` checks one record after the jobs run.

`QueuedRun` returns the run's batch for `client.Attempt`, `RunBatchFinally` runs its completion, and `QueuedRunFinish` returns the job that tells the user. Change the user's access between the dispatch and the run to test that the job authorizes again. A job keeps the panel and the tenant that it was queued from.

Without a fake, the test's synchronous queue runs everything during the request. Check the records and the notification that the run finished.

## Validate an action's input without running it

Laravel Go's test client sends a [Precognition request](https://laravel.com/go/docs/0.x/validation#precognition) from `browser.WithPrecognition()`, which adds `Precognition: true` and `Accept: application/json`. Post the input as JSON to the run's endpoint: `{record}/actions/{name}` for a record action, as `CallAction` does, or `{list}/bulk-actions/{name}` with `keys` and `input`, as `CallBulkAction` does.

Name the fields of one step with `WithHeader("Precognition-Validate-Only", "percent")`, by the keys of the input's JSON, as a wizard's step names its own. `AssertSuccessfulPrecognition()` checks the `204` of valid input. `AssertStatus(422)` with `AssertInvalid("percent")` checks the errors of invalid input. Neither request runs the action or writes a record.

## Open an action from a link

`Resource.ActionURL[A](ctx, &record)` builds the list's URL that opens the modal of the record action `A` on the record, as a notification's link does. Give it a request's context, or one from `halogentest.InTenant` in a panel with tenants. Visit the URL, then load the modal with `ActionModal`. The list checks the action's authorization as the modal opens, so a denied action opens none.

## Run one action in several panels

Send the requests to each panel's path, as its users reach it. The panel's access, locale and registration apply, and a panel that doesn't register the action answers `404`.

## See also

- How-to: [Write an action](../../actions/index.md#write-an-action)
- How-to: [Act on many records](../../actions/bulk-actions.md)
- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Test forms](forms.md)
