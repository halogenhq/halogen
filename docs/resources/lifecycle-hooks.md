---
title: Lifecycle hooks and writes
description: Change form values, reject a write, replace a model operation and resolve competing edits.
type: how-to
related:
  - resources/pages
  - resources/soft-deletes
  - resources/activity-log
  - forms/extra-inputs
  - forms/drafts-and-autosave
---

A lifecycle hook can stop a write when the stored record fails a business rule, such as a customer still having orders.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/customers.go#resources/lifecycle-hooks/1]{meta='title="admin/customers.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Initial values | `mutate_before_fill` | `MutateBeforeFill` | Change the values shown without saving. |
| Validated values | `mutate_before_create`, `mutate_before_save` | `MutateBeforeCreate`, `MutateBeforeSave` | Change form data before the write. |
| Create | `before_create`, `after_create` | `BeforeCreate`, `AfterCreate` | Check creation or work with the created record. |
| Edit | `before_save`, `after_save` | `BeforeSave`, `AfterSave` | Check the stored record or use the saved version. |
| Deletion | `before_delete`, `after_delete` | `BeforeDelete`, `AfterDelete` | Run around deletion, including a move to the trash. |
| Order | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | Inspect the records around a reorder. |
| Transactions | `database_transactions` | `DatabaseTransactions`, `WithoutDatabaseTransactions` | Enable transactions on the panel or override the panel setting on a resource. |
| Autosave | `autosave` | `Autosave` | Set the [delay before an automatic save](../rust/forms/drafts-and-autosave.md). |

## Keep operation order explicit

1. Halogen checks authorization and, for updates, any form lock and submitted version.
2. It validates the input and runs the mutation hook.
3. It calls the before hook, writes the model and saves related values.
4. It calls the after hook. A change dispatches [`RecordUpdated`](../rust/reference/events.md) on an edit.

An error stops the write. Inside a transaction, even an after hook can cause a rollback. Schedule external work with :rust[`db::after_commit`]:go[`db.AfterCommit`] so it runs only if the write succeeds.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/products.go#resources/lifecycle-hooks/2]{meta='title="admin/products.go"'}

## Change validated values [#change-the-forms-values-before-theyre-written]

Read the submitted status with :rust[`FormData::get`]:go[`FormData.Get`] and set the shipping time with :rust[`insert`]:go[`Set`]. A field the form omitted differs from a field the user cleared.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/orders.go#resources/lifecycle-hooks/3]{meta='title="admin/orders.go"'}

:::rust
Declare `input` for [extra input](../rust/forms/extra-inputs.md). Create and save hooks receive it alongside the user. Without extra input the value is `&()`.
:::

:::go
Use the fields of `FormData.Record()` with `Get` and `Set`. Use `FormWithExtra` and read [extra input](../rust/forms/extra-inputs.md) with `form.Extra` on the request context. To supply a hidden field at creation, use its `FillOnCreateFunc`.
:::

### Change what the form shows

Filling the form leaves the stored version alone. The user can change the suggested value before saving.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/filled/orders.go#resources/lifecycle-hooks/4]{meta='title="admin/orders.go"'}

## Replace a write [#replacing-writes]

Replace the model operation when a mutation alone can't express the write. Halogen still checks authorization and validation, runs the surrounding hooks and records the change.

| Option | Rust | Go | Does |
|---|---|---|---|
| Creation | `create_record` | `CreateRecordFunc` | Supply missing values and return the created record. |
| Update | `save_record` | `SaveRecordFunc` | Apply validated changes to the stored record. |
| Deletion | `delete_record` | `DeleteRecordFunc` | Choose how to remove the record. |
| One action | `create_with`, `save_with`, `delete_with` | `CreateFunc`, `SaveFunc`, `DeleteFunc` | Replace a manager creation, modal edit or deletion for that action alone. |

### Assign an order number

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/orders.go#resources/lifecycle-hooks/replacing-writes-1]{meta='title="admin/orders.go"'}

:::rust
A replacement save takes the record and validated form data. Return the saved record.
:::

:::go
A replacement save receives the stored record and the changes as `db.Values`. Return an error if applying them fails.
:::

### Erase customer details

Choose the resource hook for every deletion or configure a single Delete action. A replacement delete takes over the operation even when the resource normally keeps a trash.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/customers.go#resources/lifecycle-hooks/replacing-writes-2]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/erase/customers.go#resources/lifecycle-hooks/replacing-writes-3]{meta='title="admin/customers.go"'}

## Concurrent edits [#stale-saves]

The edit form sends the version it read. A mismatch leaves the record unchanged. The form merges independent edits and offers **Keep mine** or **Take theirs** for overlapping changes. An [autosave](../rust/forms/drafts-and-autosave.md) can open the same dialog.

### Add a save counter

By default the version uses `updated_at` when available, then falls back to a hash of the edit fields. A timestamp can miss rapid writes. A hash can miss a change outside those fields.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#resources/lifecycle-hooks/stale-saves-1]{meta='title="database/migrations/migrations.go"'}

Add :rust[`lock_version: i64`]:go[`LockVersion int64`] to the model with a database default of zero. Point :rust[`version`]:go[`Version`] at it and leave it out of the form. Increment it in other writers too.

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/stale-saves/admin/orders.go#resources/lifecycle-hooks/stale-saves-2]{meta='title="admin/orders.go"'}

Use :rust[`requires_version`]:go[`RequiresVersion`] for an action that depends on the displayed version. A custom client must send the version to get the check.

:::warning
:rust[`without_version_check`]:go[`WithoutVersionCheck`] allows a stale save to overwrite another person's changes. Remove the counter setting if you opt out.
:::

Submit two edits with the same version to check that the second leaves the first intact.

::include[../../rust/examples/shop/docs/resources-data/tests/samples/lifecycle_hooks.rs#resources/lifecycle-hooks/stale-saves-4]{meta='title="tests/conflicts.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/stale-saves/tests/conflicts_test.go#resources/lifecycle-hooks/stale-saves-4]{meta='title="tests/conflicts_test.go"'}
