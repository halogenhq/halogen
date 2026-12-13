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

Compare the edited record's version with storage before saving, then let the user resolve overlapping field changes.

Read [The life of a write](../concepts/writes.md). Version checks are on by default; an integer counter avoids timestamp precision limits.

## Add a save counter

Create a defaulted integer column, and register the migration in `database/migrations` under its name, `2026_12_10_004001_add_lock_version_to_orders_table` in Shop:

::include[../../../go/examples/shop/database/migrations/migrations.go#resources/stale-saves/1]{meta='title="database/migrations/migrations.go"'}

Add the model's field, `LockVersion int64` with `db:",default"`, and name it as the resource's version with `Version`, which takes a function that returns a pointer to an integer field of the probe:

::include[../../../go/examples/shop/docs/resources/stale-saves/admin/orders.go#resources/stale-saves/2]{meta='title="admin/orders.go"'}

Resource saves increment it. Keep it out of the form's fields and increment it in writes made outside the panel too. A form field whose column is named `version` stops the boot, since a save's version takes that key, unless the resource turns the check off with `WithoutVersionCheck`.

Without a declared counter, the version is the record's `updated_at`, when the model has one, then a hash of the edit page's fields. Timestamp precision can miss close writes; the hash doesn't observe columns that the form doesn't show. A save that changes only a belongs-to-many field's links still moves `updated_at`, so another save from the same version conflicts.

## Resolve competing edits

Edit submits its received version. A versioned update runs in a transaction that reads the record again with its row locked and compares the version. A mismatch leaves values and relationships untouched, emits no write event and flashes the other save's values as `conflict.theirs`, without the fields the user may not see.

The form merges uncontested changes. For fields both writers changed, **Someone else saved this record** offers **Keep mine** and **Take theirs**. **Keep editing** returns to the form. A retry uses the refreshed version and may conflict again if another write intervenes.

A request omitting the version doesn't receive this check, and neither does a Precognition request, since validating isn't saving. Include the token when building custom update clients.

## Cover other edit paths

Simple-resource modals, manager modals and record pages also carry versions. A conflicting autosave opens the merge dialog. A restored draft with a different version is discarded.

Custom actions opt in with `RequiresVersion` in their definition. A record that changed since the page showed it is refused before the handler runs, with a toast that says so. A resource whose records a store keeps compares the store's own tokens when the store implements `halogen.StoreVersioner`, and otherwise checks a hash of the edit page's fields before calling its `Update`.

## Choose last-write-wins explicitly

`WithoutVersionCheck` lets a save write over the record whatever version it carries, on the resource's pages and modals. Use it only for data where overwritten edits are acceptable. A versioned save holds its row lock until the write commits, so the comparison and the write see the same row.

## Test conflicting requests

Read Edit's `record.version` and submit it twice:

::include[../../../go/examples/shop/docs/resources/stale-saves/tests/conflicts_test.go#resources/stale-saves/4]{meta='title="tests/conflicts_test.go"'}

The second request carries conflict data after the first changes storage. Assert that its attempted value didn't overwrite the first write, not only that a conflict prop exists.

## See also

- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
