---
title: The life of a write
description: Follow authorization, validation, hooks, persistence, events and conflict handling through a resource write.
type: explanation
related:
  - resources/lifecycle-hooks
  - resources/stale-saves
  - resources/replacing-writes
  - reference/events
prerequisites:
  - concepts/authorization
---

A resource write coordinates the submitted fields, the record's current state and the work that follows a change. Its hooks and events give forms, relation managers and imports shared boundaries. Transactions decide what rolls back; versions detect stale edits.

## From input to stored record

A create checks the policy's `Create`; an update finds the record in the resource's scope and checks `Update`. The fields' access and expressions decide which submitted values take part: a field that the user may not see or change, or that an expression hides or disables, writes nothing. The server reads each value as its column's type and validates it with the field's rules and the resource's `RulesFunc`, which include the related records that a select may choose.

The resource then changes the values through `FormData`, runs its before hook and writes the record, through `model.Create` and `model.Update` or the write that `CreateRecordFunc` replaces. A belongs-to-many field links its related records after the record's write. The write event and the after hook see the saved record, and the handler redirects with a toast.

| Stage | Extension or result |
|---|---|
| Prepare data | `MutateBeforeCreate`, `MutateBeforeSave` |
| Check before persistence | `BeforeCreate`, `BeforeSave` |
| Persist | `model.Create` and `model.Update`, or `CreateRecordFunc` |
| Related values | Belongs-to-many links |
| Notify application code | `RecordCreated`, and `RecordUpdated` when a field changed |
| Complete | `AfterCreate`, `AfterSave`, redirect and toasts |

A failure stops every later stage. Invalid input never reaches the model. A hook that returns an error refuses the operation, rather than going on with part of the form accepted.

## Transaction boundaries

`Panel.DatabaseTransactions` runs each create, save and delete in a database transaction with its hooks and its event, and a resource leaves it with `WithoutDatabaseTransactions`. A save that carries a version, a form that `FormLockedFunc` may lock, a tree select that leaves the record out, and a create or save that links belongs-to-many records or takes a [file upload](../forms/file-upload.md) each take a transaction of their own, whatever the panel's setting.

The files of a save follow its transaction's outcome. Once it commits, Halogen deletes the uploads the save took and the files the record dropped. Once it rolls back, Halogen deletes the copies it stored, and the uploads wait for the user to save again. When the database's answer to the commit is lost, every file stays, since the record may name them.

A version comparison needs a locked row inside its transaction. Without that boundary, two saves could read the same version and both succeed. The save reads the record again with `LockForUpdate`, authorizes it again and checks the lock again before it compares.

A transaction protects the database changes on its connection. It can't roll back a remote API call or a delivered email. Put external effects in listeners that run after the commit, or in queued work with a retry design of its own.

A bulk run has an outcome per record. It doesn't promise that every selected record succeeds, and its records don't roll back together, unless the action is `Atomic`.

## Version tokens and stale edits

An edit page carries the record's version with its values: the column that the resource's `Version` names, which every save increments, else the record's `updated_at`, else a hash of the fields that the page shows. The next save compares that version with the stored record's. A mismatch writes nothing and returns a `*ConflictError`, which the page receives as its `conflict` flash, so the form shows the other save's values and the user resolves the edit.

The answer is a redirect with flash data, never Inertia's `409`, which Inertia keeps for a stale asset version. [Autosave](../forms/drafts-and-autosave.md) goes through the same comparison.

A version check keeps a save from overwriting another by accident when the page sends a version. It authorizes nobody and doesn't replace the database's constraints.

## Hooks and write events

This resource keeps a hook around an order's delete:

::include[../../../go/examples/shop/docs/concepts/writes/admin/orders.go#concepts/writes/1]{meta='title="admin/orders.go"'}

`BeforeDelete` runs before `model.Delete`, and its error refuses the delete with its message. A write's event holds the panel, the resource's slug, the record's key, the actor and the changed fields, each with its old and new value as JSON. `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` let listeners observe the resources' operations. The panel dispatches the event inside the write's transaction when it has one, so Laravel for Go holds it until the commit and drops it on a rollback. A listener that [`laravel.ListenAtDispatch`](https://laravel.com/go/docs/0.x/events#running-listeners-in-the-transaction) registers runs at once instead, in the write's transaction, and its error rolls the write back:

::include[../../../go/examples/shop/docs/concepts/writes/listeners/restock_cancelled_order.go#concepts/writes/2]{meta='title="listeners/restock_cancelled_order.go"'}

The other listeners run after the commit. Once the record is saved, a listener's error can't undo the write: the error is reported, and the user reads that the record saved, with its files. The jobs of a queued action, an export and an import carry the panel, the tenant and the user of the request that queued them. The panel's activity log reads the write events to show each record's history; dispatching an event alone creates no activity table.

The restocking listener observes a status change. A real stock workflow also defines what a repeated cancel does and how inventory reconciles. Its test asserts the change the event carries and the stock that the database holds after it.

## Why it works this way

One write path for every page shape keeps one set of validation rules. Replacing the record's write with `CreateRecordFunc` keeps the checks around it, so the application doesn't reproduce them.

Events and policy checks per record cost more than one unscoped SQL statement for a whole selection, but they keep the application's boundaries around each operation. Filament's lifecycle hooks are a familiar extension point; Halogen gives its hooks the record and its form's values as Go types.

An after hook isn't a durable job. Choose the queue and the after-commit boundary by whether a failure should refuse the database change or retry the work on its own.

## See also

- How-to: [Write an action](../actions/write-an-action.md)
- How-to: [Run long actions in the background](../actions/queued-actions.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Explanation: [How a panel handles a request](request-lifecycle.md)
