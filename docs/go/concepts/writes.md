---
title: The life of a write
description: Follow authorization, validation, hooks, persistence, events and conflict handling through a resource write.
type: explanation
related:
  - resources/lifecycle-hooks
  - reference/events
prerequisites:
  - users-and-access/authorization
---

When a staff member saves an order, Halogen checks the submitted values against the order as it is stored, writes it and tells the rest of the application. Your [hooks](../../resources/lifecycle-hooks.md) and listeners join that path at fixed stages. The stage that a step runs in decides what a failure undoes.

## From input to stored record

A create asks the policy's `Create`. An update finds the record within the [resource's scope](../../users-and-access/authorization.md#reachable-records) and asks `Update`. The fields' access and expressions then decide which submitted values take part. A field that the user may not see or change writes nothing, and so does a field that an expression hides or disables.

The server reads each value as its column's Go type and validates it with the field's rules and the resource's `RulesFunc`. The rules check that a select's related record is one that the user could choose. Invalid input returns errors by field, and nothing is written.

| Stage | What runs |
|---|---|
| Prepare the values | `MutateBeforeCreate` or `MutateBeforeSave`, over the form's values as `FormData` |
| Check the operation | `BeforeCreate` or `BeforeSave` |
| Write the record | `model.Create` or `model.Update`, or the function that `CreateRecordFunc` or `SaveRecordFunc` sets in its place |
| Write related data | The links of a belongs-to-many field, the records of a [has-many repeater](../../forms/repeater.md#edit-related-records) and the record of a [layout over a relationship](../../forms/sections.md#edit-one-related-record), which comes before the form's record when that one belongs to it |
| Run your own follow-up | `AfterCreate` or `AfterSave`, over the saved record |
| Dispatch the change | `RecordCreated`, or `RecordUpdated` when a field changed |
| Finish the request | A redirect and the toast |

An error ends the write at its stage. Whether an earlier database change survives depends on the transaction around it.

## Transaction boundaries

`Panel.DatabaseTransactions` runs each create, save and delete in a database transaction with its hooks and its event, and a resource leaves it with `WithoutDatabaseTransactions`. These writes take a transaction whatever the setting:

- A save that carries a version, or whose form `FormLockedFunc` may lock.
- A create or a save that links belongs-to-many records, writes the records of a has-many repeater or of a layout over a relationship, or takes a [file upload](../../forms/file-upload.md).
- A save whose tree select must keep the record out of its own branch.

The files of a save follow its transaction. Once it commits, Halogen deletes the uploads that the save took and the files that the record dropped. Once it rolls back, Halogen deletes the copies that it stored, and the uploads wait for the user to save again. When the database's answer to the commit is lost, every file stays, since the record may name them. A delete for good takes [the record's files](../../forms/file-upload.md#keep-or-remove-stored-files) with it once it commits.

A save in a transaction reads the record again with `LockForUpdate`, authorizes it again and checks the form's lock again, since another write may have come first. A version is compared with that row. Without the lock, two saves could read the same version, both pass and overwrite each other.

A rollback covers the database work on its connection. It can't recall an email or reverse a call to a remote API. Put such an effect in a listener that runs after the commit, or in a job that decides how it retries. An action whose user waits for a service's answer [leaves the transaction](../../actions/index.md#call-a-service).

A bulk run has an outcome for each record. One order can ship while the policy refuses another in the same selection, unless the action is `Atomic`.

## Version tokens and stale edits

An Edit page carries the record's version with its values. It's the column that the resource's `Version` names, which every save increments, else the record's `updated_at`, else a hash of the fields that the page shows. The version of a form with a has-many repeater or a layout over a relationship covers the related records too.

The next save compares that version with the stored record's. On a mismatch it writes nothing, and the panel redirects back with a `conflict` flash that holds the other save's values, so the form can show both and the user resolves the edit. Inertia keeps its own `409` for a stale asset version. [Autosave](../../forms/drafts-and-autosave.md) makes the same comparison.

A version guards against an accidental overwrite when the request sends one. It authorizes nobody, and the database still needs its constraints. [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves) covers the choice of a version.

## Hooks and write events

This resource refuses to delete an order that has left the warehouse:

::include[../../../go/examples/shop/docs/concepts/writes/admin/orders.go#concepts/writes/1]{meta='title="admin/orders.go"'}

`BeforeDelete` runs before `model.Delete`, or the function that `DeleteRecordFunc` sets. Its error refuses the delete with its message and its status, `409` here. The create and save hooks read the values of fields that no column stores with [`form.Extra`](../../forms/field-basics.md#extra-inputs).

A write's [event](../reference/events.md#write-events) holds the panel, the resource's slug, the record's key, the actor and the changed fields, each with its old and new value as JSON. `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` let a listener observe every resource at once. This one puts a cancelled order's units back in stock:

::include[../../../go/examples/shop/docs/concepts/writes/listeners/restock_cancelled_order.go#concepts/writes/2]{meta='title="listeners/restock_cancelled_order.go"'}

Register it with [`laravel.ListenAtDispatch`](https://laravel.com/go/docs/0.x/events#running-listeners-in-the-transaction), and it runs in the write's transaction, where its error rolls the write back. Any other listener waits for the commit, and a rollback drops its event. Once the record is saved, a listener's error can't undo the write: the error is reported, and the user reads that the order saved.

The jobs of a queued action, an export and an import carry the panel, the tenant and the user of the request that queued them. The panel's [activity log](../../resources/activity-log.md) builds each record's history from the write events, and needs a store of its own.

Test the change of status and the stock that the database holds after it. Decide what happens when an order reopens and is cancelled again.

## Why it works this way

Forms, relation managers and imports go through the same stages, so a hook runs at the same point in each. [`CreateRecordFunc`, `SaveRecordFunc` and `DeleteRecordFunc`](../../resources/lifecycle-hooks.md#replacing-writes) replace the model's write and keep the checks around it.

Filament has lifecycle hooks at the same stages. Halogen's receive the record and the form's values as Go types.

Asking the policy and dispatching an event for each record costs more than one SQL statement over a whole selection. In return, your application decides about each record and accounts for each result.

Choose where a failure belongs. A stock change that must succeed with the order goes in the write's transaction. A delivery that can retry goes in a job after the commit.

## See also

- How-to: [Run code around a write](../../resources/lifecycle-hooks.md)
- How-to: [Replace a write](../../resources/lifecycle-hooks.md#replacing-writes)
- Reference: [Events](../reference/events.md)
- Testing: [Test events, notifications and collaboration](../../test-and-deploy/test-actions.md#events-and-notifications)
