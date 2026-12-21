---
title: Handle concurrent edits
description: Check record versions before updates, resolve conflicting fields, and use an integer counter for concurrent edits.
type: how-to
related:
  - concepts/writes
  - forms/drafts-and-autosave
  - actions/write-an-action
  - testing/resources
prerequisites:
  - concepts/writes
---

When two people edit one order, let the second editor compare changes before overwriting the first save. Halogen checks versions by default during [resource writes](../concepts/writes.md).

## Add a save counter

For orders that can change twice within one timestamp tick, add an integer counter. This migration gives `orders.lock_version` a default of zero. Register it in `database/migrations` under its name, `2026_12_10_004001_add_lock_version_to_orders_table` in Shop.

::include[../../../go/examples/shop/database/migrations/migrations.go#resources/stale-saves/1]{meta='title="database/migrations/migrations.go"'}

Add `LockVersion int64` with `db:",default"` to the order model. Name it as the resource's version with `Version`, which takes a function that returns a pointer to an integer field of the probe, and leave it out of the form.

::include[../../../go/examples/shop/docs/resources/stale-saves/admin/orders.go#resources/stale-saves/2]{meta='title="admin/orders.go"'}

Resource saves increment the counter, including a save that [`SaveRecordFunc` replaces](replacing-writes.md) when the function doesn't. Increment it in other code that writes orders too. A form field whose column is named `version` stops the boot, since a save's version takes that key.

Without a counter, the version is the record's `updated_at`, when the model has one, and else a hash of the edit page's fields. A timestamp can miss two close writes, and the hash misses a change to a column that the form doesn't show. A save that changes only a belongs-to-many field's links still moves `updated_at`, so another save from the same version conflicts.

## Resolve competing edits

Edit sends the version that it received. A versioned update runs in a transaction that reads the record again with its row locked, compares the version and holds the lock until the write commits. A mismatch leaves the values and relationships intact, emits no write event and flashes the other save's values as `conflict.theirs`, without the fields that the user may not see.

The form merges changes that don't overlap. For a field that both editors changed, **Someone else saved changes first** offers **Keep mine** and **Take theirs**. **Keep editing** returns to the form. A retry sends the refreshed version and can conflict again.

A request without the version skips this check, and so does a Precognition request, since validating isn't saving. A custom client must send the version to get the check.

## Cover other edit paths

Simple-resource modals, relation manager modals and record pages carry versions too. A conflicting autosave opens the merge dialog, and Halogen discards a restored draft whose version differs.

A custom action opts in with `RequiresVersion` in its definition: a record that changed since the page showed it is refused before the handler runs, with a toast that says so. A [record store](record-stores.md) compares its own versions when it implements `halogen.StoreVersioner`, and otherwise Halogen checks a hash of the edit page's fields before calling its `Update`.

## Choose last-write-wins explicitly

`WithoutVersionCheck` lets a save write over the record whatever version it carries, on the resource's pages and modals. Use it only when users can afford to lose competing edits. Combining it with `Version` stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its Version names the column that versions the records, which WithoutVersionCheck doesn't check: remove one of them
```

## Test conflicting requests

Read Edit's `record.version` and submit it twice.

::include[../../../go/examples/shop/docs/resources/stale-saves/tests/conflicts_test.go#resources/stale-saves/4]{meta='title="tests/conflicts_test.go"'}

The second request carries the conflict's data after the first changes storage. Assert that its value didn't overwrite the first write, not only that a conflict prop exists.

## See also

- How-to: [Keep drafts and autosave](../../forms/drafts-and-autosave.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
