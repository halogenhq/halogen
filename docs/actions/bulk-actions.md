---
title: Bulk Actions
description: Run an action on every record your team selects, and report which ones stayed behind.
type: how-to
related:
  - actions/index
  - actions/queued-actions
  - actions/results-and-undo
  - resources/listing-records
  - users/authorization
filament: BulkAction
api:
  rust: halogen::BulkAction
  go: halogenhq.dev/halogen/action.Bulk
---

## Introduction

A bulk action runs on the records someone selects in a list. Your team can ship twenty orders at once instead of opening each one.

:rust[Implement `BulkAction` for the resource.]:go[Implement `action.Bulk` for the model.] Halogen asks :rust[`authorize`]:go[`Authorize`] about each selected order, then calls :rust[`handle`]:go[`Handle`] once for each one the user may ship:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/shipping/mark_as_shipped.go#actions/bulk-actions/1]{meta='title="admin/mark_as_shipped.go"'}

An order the user may not ship is skipped, and the others go through. The :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`] call clears the checkboxes at the end.

The button, the modal and the fields work as they do in [any other action](index.md).

## Adding the action to the list

:rust[Pass the type to `add` in `toolbar_actions`.]:go[Pass it to `ToolbarActions` with `action.NewBulkAction`.] Your list replaces the default one, so add **Delete** again if you want to keep it:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/2]{meta='title="src/admin/resources/orders.rs" preview="An orders list with one order selected, and a selection bar over the header offering Mark as shipped and Delete."'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/orders.go#actions/bulk-actions/2]{meta='title="admin/orders.go"'}

The bar covers the column names once something is selected. It shows every bulk action as a button of its own, including the ones you put in a :rust[`BulkActionGroup`]:go[group]. Red actions come last, and those without room go in a **More** menu. The search and the filters stay above it. Your team clears the selection with the cross or Escape.

### Limiting the selection

A list shows checkboxes when it has a bulk action. Use :rust[`selectable`]:go[`Selectable`] on the table to show them without one, for example when a [row action reads the selection](#reading-the-selection-from-a-row).

By default, your team may select up to 1,000 records. Use :rust[`max_selectable_records`]:go[`MaxSelectableRecords`] to change that. A page can't hold more records than the limit, and the largest page has 100 by default. If your limit is below 100, choose smaller pages too:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/selectable]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/outcomes/orders.go#actions/bulk-actions/selectable]{meta='title="admin/orders.go"'}

### Selecting every match

When someone selects a whole page, the bar offers to select every record that matches. They may still leave some out. Halogen then runs the list's search, filters and tab again on the server, and takes the records that match at that moment.

The list may have changed since the page loaded, for example because you removed a filter or one of its options. The action would then run on more records than your team saw, so Halogen runs it on none. The user goes back to the list, where a toast asks them to check the filters. A filter the user isn't allowed to see gets the same answer. A [script](../ai-and-api/http-api.md) that sends such a filter gets a `422` that names it.

Use :rust[`select_current_page_only`]:go[`SelectCurrentPageOnly`] on the table to remove the offer. Your team may still tick rows on several pages. See [Limiting bulk selection](../tables/sorting-and-pagination.md#limiting-bulk-selection) for an example.

## Checking each record

Halogen takes the records one by one, in the order they were ticked. With every match selected, it takes them in the order of their keys. Each record must still be visible, enabled and allowed for this action. If you turn on :rust[`database_transactions`]:go[`DatabaseTransactions`], each record gets a transaction of its own, and access is checked again inside it.

If you use :rust[`requires_version`]:go[`RequiresVersion`], a record that [changed since the user selected it](results-and-undo.md#requiring-the-version-the-user-saw) stays behind. This needs rows that were ticked one by one, so it doesn't work with every match selected.

:::warning
After 20 seconds, Halogen doesn't start on another record. It lets the current one finish and leaves the rest as they were. If a run may take longer, [put it on the queue](queued-actions.md).

This limit doesn't apply when you [change all records or none](#changing-all-records-or-none) or [handle the selection in one call](#handling-the-selection-in-one-call).
:::

### Skipping a record

Your handler may find that a record needs nothing, or can't be changed. Return :rust[`Skip`]:go[`action.Skip`] to leave it out, or :rust[`Fail`]:go[`action.Fail`] to report a problem. Both take the reason:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/skip]{meta='title="src/admin/actions/refund_selected.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/outcomes/orders.go#actions/bulk-actions/skip]{meta='title="admin/refund_selected.go"'}

The toast groups the records by reason. It shows up to three reasons and names up to three records for each. Records with any other reason are counted together without it. Any other error also counts as a failure. If it has a status such as `409`, its message is the reason.

### Understanding the result

Halogen reports one of four outcomes for each selected record. You'll see these names in [events](../reference/events.md) and [tests](../testing/actions-and-accounts.md):

| Outcome | What happened |
|---|---|
| :rust[`Succeeded`]:go[`schema.OutcomeSucceeded`] | Your handler finished. |
| :rust[`Rejected`]:go[`schema.OutcomeRejected`] | A check refused the record, or your handler skipped it. |
| :rust[`Failed`]:go[`schema.OutcomeFailed`] | Your handler returned an error. |
| :rust[`NotAttempted`]:go[`schema.OutcomeNotAttempted`] | The run stopped before this record, or its work was rolled back. |

### Changing the message

By default, the toast counts the records. Use :rust[`success_notification_title`]:go[`SuccessNotificationTitle`] for a run where every record went through, and :rust[`failure_notification_title`]:go[`FailureNotificationTitle`] for one where some didn't:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/titles]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/outcomes/orders.go#actions/bulk-actions/titles]{meta='title="admin/mark_as_shipped.go"'}

The reasons still appear below the title. To change the default titles in the whole panel, [translate](../panels/languages.md) `bulk_actions.ran` and `bulk_actions.ran_and_skipped`.

## Changing all records or none

A sale should start for every product at once, or not at all. Use :rust[`atomic`]:go[`Atomic`] to run the whole selection in one transaction:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/3]{meta='title="src/admin/actions/put_on_sale.rs" preview="A Put on sale modal for one selected product with a required Discount field in percent."'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/put_on_sale.go#actions/bulk-actions/3]{meta='title="admin/put_on_sale.go"'}

If one product fails, Halogen takes back the discounts it already saved. A product that is only skipped or refused doesn't stop the others.

A rollback covers your database only. It can't take back an email or a payment.

## Handling the selection in one call

Sometimes you need all the records together, for example to send one email to many customers. :rust[Implement `BulkCollectionAction` and add it with `add_collection`]:go[Implement `action.BulkCollection` and add it with `action.NewBulkCollectionAction`]. The handler receives a list and returns one [result](results-and-undo.md):

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/4]{meta='title="src/admin/actions/email_customers.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/email_customers.go#actions/bulk-actions/4]{meta='title="admin/email_customers.go"'}

Your message is the whole toast, and Halogen doesn't count the records it left out. Without a message of your own, the toast counts them as usual.

The list holds only the customers this user may write to. All of them are in memory at once, so keep the selection to a sensible size.

## Reading the selection from a row

Suppose one product has the right category and you want to copy it to others. Your team selects the others, then runs an action on the product's own row. Use :rust[`access_selected_records`]:go[`AccessSelectedRecords`] to put the selection in the action's input:

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/5]{meta='title="src/admin/actions/copy_category.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/copy_category.go#actions/bulk-actions/5]{meta='title="admin/copy_category.go"'}

The input receives the keys used in the records' addresses, which are slugs here. Halogen only checked access to the row's own product, so check each of the others yourself. The sample also skips the product it copies from.

In a page's header there's no list, so the selection is empty.

## Available methods

An action on a selection also has the [methods every action shares](index.md#available-methods) and the [methods for its modal](modals.md#available-methods).

| Option | Rust | Go | Does |
|---|---|---|---|
| Checkboxes | `selectable` | `Selectable` | Show them on a table without a bulk action. |
| Limit | `max_selectable_records` | `MaxSelectableRecords` | Change the limit of 1,000 records. |
| Current page | `select_current_page_only` | `SelectCurrentPageOnly` | Remove the offer to select every matching record. |
| After the run | `deselect_records_after_completion` | `DeselectRecordsAfterCompletion` | Clear the selection. |
| One transaction | `atomic` | `Atomic` | Change every record or none. |
| Version check | `requires_version` | `RequiresVersion` | Leave behind records that changed since they were selected. |
| Titles | `success_notification_title`, `failure_notification_title` | `SuccessNotificationTitle`, `FailureNotificationTitle` | Change the toast's title. |
| Leaving out a record | `Skip`, `Fail` | `action.Skip`, `action.Fail` | Skip a record or report a problem, with a reason. |
| Selection in a row | `access_selected_records` | `AccessSelectedRecords` | Give a record action the selected keys. |
| Adding | `add`, `add_collection`, `BulkActionGroup` | `NewBulkAction`, `NewBulkCollectionAction`, `NewActionGroup` | List bulk actions in the toolbar. |
