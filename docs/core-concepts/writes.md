---
title: The life of a write
description: How resource writes coordinate authorization, validation, hooks, transactions, concurrent edits and write events.
type: concept
related:
  - resources/lifecycle-hooks
  - resources/stale-saves
  - resources/replacing-writes
  - reference/events
  - realtime-and-collaboration/activity-log
prerequisites:
  - core-concepts/authorization
---

A resource write coordinates access, submitted values and the work that follows a database change. Its hooks and events give those rules a place to run whether the user saves a page or uses another resource operation. Transactions and version tokens determine what happens when a step fails or two users save together.

## The steps of a create or an update

Saving an order follows this sequence:

1. **Find and authorize.** A create asks `create`; an update finds the scoped record and asks `update`. A locked form refuses the update.
2. **Check concurrency.** An update carrying a version locks and rechecks the record before comparing versions. A stale version stops the save; see [Version tokens](#version-tokens).
3. **Validate and prepare.** Decode fields as their column types, apply field and resource rules, check related choices and store uploads.
4. **Mutate the data.** `mutate_before_create` or `mutate_before_save` adjusts the typed `FormData`.
5. **Run the before hook.** `before_create(user)` or `before_save(record, user)` can refuse the operation.
6. **Write.** Apply the model setters, or the resource's `create_record` or `save_record` replacement. Enforce tenant ownership on what is written.
7. **Write relationships.** Sync many-to-many values and save related records handled by the form.
8. **Dispatch the event.** Emit `RecordCreated`, or `RecordUpdated` when values changed.
9. **Run the after hook.** Pass the saved record to `after_create` or `after_save`.
10. **Respond.** Return the selected redirect and user feedback.

A delete authorizes the record, runs `before_delete`, performs the model deletion, soft deletion or `delete_record` replacement, dispatches `RecordDeleted`, and runs `after_delete`. Bulk deletion repeats the operation per record and skips denials.

Actions have their own typed input and `authorize` method. They validate that input, execute `handle` and dispatch an action event. Sharing the resource boundary does not make an action handler a form save: the handler determines the action's work.

## Hooks and validation

Use field and resource rules for invalid values so errors appear on the relevant inputs. Use a before hook to refuse an operation based on the record or application state. An after hook handles work that needs the saved record.

Hooks return `laravel::Result<()>` and can be asynchronous. An error stops the operation and rolls back database work when the write has a transaction. The browser receives the error as feedback with its input preserved. This hook prevents deletion of orders outside the pending and processing states:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// An order that left the warehouse stays on the books: cancel it instead.
    async fn before_delete(order: &Order, _user: &User) -> laravel::Result<()> {
        if !order.status.is_open() {
            return Err(laravel::abort_with(
                409,
                format!("Order #{} has shipped. Cancel it instead.", order.number),
            ));
        }
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

[Run code before and after a write](../resources/lifecycle-hooks.md) covers the signatures. [Replace a write](../resources/replacing-writes.md) describes changing the persistence step while retaining its surrounding validation and hooks.

## Transactions

`Panel::database_transactions()` places each panel write and its hooks, relationship writes, tenant checks and at-dispatch listeners in a transaction. A resource overrides the setting with `database_transactions = true` or `false`. A database error or hook error rolls back the work covered by that transaction.

Some guarantees require a transaction even when the panel setting is off: a version-checked update, a write syncing many-to-many values or has-many repeater records, and updates whose forms can lock or contain a tree.

A database rollback does not undo an external side effect such as sending mail. Put work that must wait for a successful commit in a listener that runs after commit.

## Version tokens

The edit page carries a version token, and saving sends it back. The server compares it against the locked record. If the record changed, the save writes nothing and the browser presents the stored values for resolving conflicting fields. [Handle concurrent edits](../resources/stale-saves.md) explains the merge.

The resource chooses its version source in this order:

| Source | Behavior |
|---|---|
| An integer column named by `version` | Incremented on saves; detects successive changes within a second |
| `updated_at` | Uses the model's timestamp; its precision can miss changes within a second |
| A hash of the projected record | Detects changes to the values the projection contains |

Other form saves, including modals, autosaves and individually saved sections, carry versions too. Actions require them when configured with `requires_version()`. SQLite takes the write lock at the start of the transaction, allowing concurrent saves to resolve as a stale version rather than a lock-upgrade failure.

## Events and activity

`halogen::events` defines `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. Events identify the panel, resource, record and actor, with field values before and after. Updates with no changes emit no record-update event. Secret values, including `PasswordHash`, `Encrypted` and non-serialized columns, are redacted.

A listener marked `#[listener(at_dispatch)]` runs during dispatch. When the write is transactional, that listener's database changes commit or roll back with it. This illustration restocks the items of a cancelled order:

```rust,standalone_crate {title="src/listeners.rs"}
# use app::*;
use halogen::events::RecordUpdated;
use laravel::event::{Event, listener};

use crate::models::{OrderItem, Product};

/// Puts a cancelled order's items back on the shelf, with the save that cancels it.
#[listener(at_dispatch)]
pub async fn restock_cancelled_order(event: Event<RecordUpdated>) -> laravel::Result<()> {
    let cancelled = event
        .change("status")
        .is_some_and(|status| status.new == "cancelled");
    let Some(order_id) = event.key.as_i64().filter(|_| event.resource == "orders" && cancelled)
    else {
        return Ok(());
    };
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;
    for item in items {
        if let Some(mut product) = Product::find(item.product_id).await? {
            product.increment(Product::stock, item.quantity).await?;
        }
    }
    Ok(())
}
# fn main() {}
```

Other listeners run after commit when there is a transaction. Jobs dispatched from hooks inherit the hidden `halogen::events::ACTOR` and `PANEL` context values.

A configured [activity log](../realtime-and-collaboration/activity-log.md) stores write events and presents the record's changes as a timeline. [One panel, three doors](three-doors.md) explains the origin information associated with writes through MCP and the HTTP API.

## Why it works this way

Resource operations reuse validation and persistence hooks so modals, relation managers and imports do not need independent implementations of those rules. An import still has its own input mapping and write context; the common resource lifecycle is the boundary it reuses.

Per-record writes make per-record policies, events and activity possible. That costs more queries than a bulk SQL update. Transactions let database listeners participate in the same commit rather than recording an operation that later rolls back.

Version checks make conflicting edits visible to the user. The browser receives the conflict through a redirect and flash data because Inertia reserves `409` for its own version handling.

## See also

- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- How-to: [Replace a write](../resources/replacing-writes.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
