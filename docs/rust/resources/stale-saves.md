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

For orders that can change twice within one timestamp tick, add an integer counter. This migration gives `orders.lock_version` a default of zero.

::include[../../../rust/examples/shop/docs/resources-data/src/stale_saves.rs#resources/stale-saves/1]{meta='title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"'}

Add `#[default]` and `pub lock_version: i64` to the order model. Point the resource's `version` argument at that column. Leave it out of the form.

::include[../../../rust/examples/shop/docs/resources-data/src/stale_saves.rs#resources/stale-saves/2]{meta='title="src/admin/resources/orders.rs"'}

Resource saves increment the counter, including [replacement saves](replacing-writes.md). Increment it in other code that writes orders too.

Without a counter, Halogen uses `updated_at` if available. Otherwise it hashes the values selected for Edit. That hash can't detect changes to omitted columns. Has-many form values contribute to the token so changes to related rows can invalidate a save. A save that changes only a many-to-many field's links moves `updated_at` too, and the hash covers the links, so another save from the same version conflicts.

## Resolve competing edits

Edit sends the version it received. Halogen compares it under a write lock and holds the lock through the transaction. A mismatch leaves the record and relationships intact and emits no write event. Custom clients must include the token to get this check.

The form merges changes that don't overlap. For a field both editors changed, **Someone else saved changes first** offers **Keep mine** and **Take theirs**. Choose **Keep editing** to return to the form. A retry sends the refreshed version and can conflict again.

## Cover other edit paths

Simple and manager modals, record pages and section saves carry versions too. A conflicting autosave opens the dialog. Halogen discards a restored draft if its version differs.

Enable `requires_version()` on a custom action to stop a stale request before its handler and show a danger message. A [record store](record-stores.md) compares its own token in `update`. Without one, Halogen checks the edit projection's hash before calling the store.

## Choose last-write-wins explicitly

Use `without_version_check` only when users can afford to lose competing edits. It disables update comparisons and action tokens. Combining it with `version` fails compilation.

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

## Test conflicting requests

Test the registered `app::admin::resources::OrderResource` with its full form data. Sam opens Edit. Olivia saves **Gift wrap**. Sam submits **Leave at the door** with the version both editors saw.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/stale_saves.rs#resources/stale-saves/4]{meta='title="tests/conflicts.rs"'}

The test checks `conflict.theirs.notes` after the redirect. It also reloads the order to prove that Olivia's note survived.

## See also

- How-to: [Keep drafts and autosave](../../forms/drafts-and-autosave.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
