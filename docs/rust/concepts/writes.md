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
  - users-and-access/authorization
---

When a staff member saves an order, Halogen checks the submitted values against the order they can reach. A hook can refuse the operation. A listener can react to the change. Where you put each step determines what happens if it fails.

## From input to stored record

Create starts with the resource's `create` ability. Update finds the record within the [resource scope](../../users-and-access/authorization.md#reachable-records) and checks `update`. The server evaluates field access and form expressions before deciding which submitted values participate.

Halogen decodes those values using the model column types. It applies validation rules and checks related keys against the available records. Invalid input returns field errors before persistence.

| Stage | What runs |
|---|---|
| Prepare typed data | `mutate_before_create` or `mutate_before_save` |
| Check the operation | `before_create` or `before_save` |
| Write the record | Model setters or your `create_record` or `save_record` replacement |
| Write related data | Many-to-many synchronization, has-many writes and the record of a [layout over a relation](../layouts/section-and-fieldset.md#groupbelongs_to), which comes before the form's record when that one belongs to it |
| Run your own follow-up | `after_create` or `after_save`, over the saved record |
| Dispatch the change | `RecordCreated` or, for a change, `RecordUpdated` |
| Finish the request | A redirect and feedback |

An error stops the remaining stages. Whether an earlier database change survives depends on the transaction around the write.

## Transaction boundaries

The panel can wrap writes in database transactions. A resource can choose its own setting. Some operations require a transaction regardless of the default. A has-many repeater and a layout over a related record need the changes of both records to succeed together, and a form with a [file upload](../forms/file-upload.md) needs its stored files to end as the record does.

The files follow the transaction's outcome. Once it commits, Halogen deletes the uploads the save took and the files the record dropped. Once it rolls back, Halogen deletes the copies it stored, and the uploads wait for the user to save again. When the database's answer to the commit is lost, every file stays, since the record may name them. A delete for good takes [the record's files](../forms/file-upload.md#without_deleting_files_with_record) with it once it commits.

A versioned save compares the submitted version with a locked row. Without the lock, two requests could read the same version, both pass the comparison and overwrite each other. Checks that depend on a form lock also need a consistent record.

A rollback covers database work on that connection. It can't recall an email or reverse a remote API call. Schedule those effects after commit and decide how a job should handle a retry. An action whose user waits for a service's answer [leaves the transaction](../actions/write-an-action.md#call-a-service).

Check bulk outcomes per record. A successful change to one order can coexist with a refusal on another order in the same selection.

## Version tokens and stale edits

Edit can send `record.version` alongside the values the user sees. Suppose two staff members open the same order. One changes its shipping country. When the other submits the earlier version, Halogen leaves the stored country intact.

The panel redirects with conflict data in flash. The form can show the stored values so the user can resolve the edit. Inertia reserves its own `409` exchange for asset version changes. Autosave checks the submitted record version too.

A version protects against an accidental overwrite when the client supplies it. The request still needs authorization and the database still needs its constraints. See [concurrent edits](../resources/stale-saves.md) for version choices.

## Hooks and write events

This `OrderResource` uses `OrderPolicy` and identifies orders by number. The form requires that number and the list makes it searchable. The async `before_delete` hook takes the order and user and checks the order's status before deletion.

::include[../../../rust/examples/shop/docs/concepts/src/writes.rs#concepts/writes/1]{meta='title="src/admin/resources/orders.rs"'}

Only pending and processing orders pass `is_open()`. For other states the hook returns an error with status `409`. Keep the rest of the required Create fields in your full resource.

[Write events](../reference/events.md#write-events) let other application code observe a change. A listener can inspect the actor, resource, primary key and changed fields. This listener imports `RecordUpdated`, Laravel Rust's `Event` and `listener`, and the two models it needs to restore stock.

::include[../../../rust/examples/shop/docs/concepts/tests/samples/writes.rs#concepts/writes/2]{meta='title="src/listeners.rs"'}

`restock_cancelled_order` checks the resource and the change to cancelled. It uses the numeric event key to find the order's items. For each product it can still find, it increments stock by the item's quantity.

`#[listener(at_dispatch)]` runs this work during dispatch. If the save uses a transaction, the stock changes share it, and its error rolls the save back. Other listeners wait for commit. Once the record is saved, a listener's error can't undo the save: the error is reported, and the user reads that the order saved, with its files. Jobs carry the actor and panel context. A configured activity log uses the events to build record history and needs its own store.

Test the transition and the resulting stock with the listener running. Decide what should happen if an order reopens and gets cancelled again.

## Why it works this way

Forms, relation managers and imports can use the same resource rules. Replacing a persistence step leaves the checks around it in place. Like Filament, Halogen offers lifecycle hooks. Here the hooks receive typed data and records.

Checking policies and dispatching events per record costs more than one bulk SQL statement. It also lets the application decide which records may change and account for each result.

Choose where failures belong. If a stock change must succeed with the order, keep both in the same transaction. If delivery can retry independently, use a queued job after commit.

## See also

- **How-to** [Run code around a write](../resources/lifecycle-hooks.md)
- **How-to** [Replace a write](../resources/replacing-writes.md)
- **Reference** [Events](../reference/events.md)
- **Testing** [Test events and notifications](../testing/events-and-notifications.md)
