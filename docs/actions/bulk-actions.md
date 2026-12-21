---
title: Bulk actions
description: Run an action for each selected record or handle the allowed records together, with control over failures and selection limits.
type: how-to
related:
  - actions/placing-actions
  - actions/results
  - actions/queued-actions
  - test-and-deploy/test-actions
prerequisites:
  - actions
filament: BulkAction
api:
  rust: halogen::action::BulkAction
  go: halogenhq.dev/halogen/action.Bulk
---

Ship the open orders in a selection and tell staff which orders stayed behind.

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/admin/mark_as_shipped.go#actions/bulk-actions/1]{meta='title="admin/mark_as_shipped.go"'}

Register the action with :rust[`BulkActions::add` in `toolbar_actions`]:go[`action.NewBulkAction` in `ToolbarActions`]. Group deletion separately so shipping stays in view.

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/admin/orders.go#actions/bulk-actions/2]{meta='title="admin/orders.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Selection | `selectable` | `Selectable` | Shows checkboxes even without bulk actions. |
| Table limit | `max_selectable_records` | `MaxSelectableRecords` | Caps the selection at 1,000 by default. |
| Clear selection | `deselect_records_after_completion` | `DeselectRecordsAfterCompletion` | Clears checkboxes after the run. |
| Version check | `requires_version` | `RequiresVersion` | Compares each supplied row version. |
| One transaction | `atomic` | `Atomic` | Rolls back the writes together on failure. |
| Success title | `success_notification_title` | `SuccessNotificationTitle` | Replaces the default success count. |
| Failure title | `failure_notification_title` | `FailureNotificationTitle` | Replaces the title for incomplete work. |
| Selected keys | `access_selected_records` | `AccessSelectedRecords` | Fills a record action's input from the selection. |

## Check each order [#how-a-bulk-run-goes]

Users can choose rows or select all matches and exclude individual orders. Halogen reapplies the list's search and filters within the resource scope. Version checks require individual selection. A changed order is rejected while the others can proceed.

The server validates the input and checks visibility, disabled state and authorization per record. With :rust[`database_transactions`]:go[`DatabaseTransactions`] enabled, each write normally gets its own transaction. The server locks the row and checks access again. [Queue the run](queued-actions.md) if it might exceed the request's 20-second bulk work budget.

The toast groups skipped records by reason and names up to three records per reason. Use panel :rust[`translations`]:go[`Translations`] for the default titles `bulk_actions.ran` and `bulk_actions.ran_and_skipped`.

| Outcome | Cause |
|---|---|
| :rust[`Succeeded`]:go[`schema.OutcomeSucceeded`] | The handler completed. |
| :rust[`Rejected`]:go[`schema.OutcomeRejected`] | A check refused the record or the handler returned :rust[`Skip`]:go[`action.Skip`]. |
| :rust[`Failed`]:go[`schema.OutcomeFailed`] | The handler returned :rust[`Fail`]:go[`action.Fail`] or another error. |
| :rust[`NotAttempted`]:go[`schema.OutcomeNotAttempted`] | The run stopped early or rolled back the work. |

## Run on all or none

An inactive product fails the sale and rolls back earlier discounts. A rejection still skips only its own product. A rollback can't recall email or reverse a payment.

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/3]{meta='title="src/admin/actions/put_on_sale.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/put_on_sale.go#actions/bulk-actions/3]{meta='title="admin/put_on_sale.go"'}

## Handle the selection in one call

Register :rust[`BulkCollectionAction` with `add_collection`]:go[`action.NewBulkCollectionAction`]. The handler receives the allowed customers together and returns one result. Limit the selection to what fits in memory. Shop queues one message with the customers as blind copies.

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/4]{meta='title="src/admin/actions/email_customers.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/email_customers.go#actions/bulk-actions/4]{meta='title="admin/email_customers.go"'}

## Read the selection from a record action

Put **Copy category to selected** on the source product. The input holds selected route keys, which are product slugs. Skip the source and check update access for each destination. A page header supplies no selection.

::include[../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/5]{meta='title="src/admin/actions/copy_category.rs"'}

::include[../../go/examples/shop/docs/actions/bulk-actions/admin/copy_category.go#actions/bulk-actions/5]{meta='title="admin/copy_category.go"'}
