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

A resource write coordinates the submitted fields, the record's current state and the work that follows a change. Its hooks and events provide shared boundaries for forms, relation managers and imports. Transactions determine what rolls back; version tokens detect stale edits.

## From input to stored record

A create checks `create`; an update resolves the scoped record and checks `update`. Field authorization and expressions determine which submitted values may participate. The server decodes values as column types and applies validation, including related-record choices.

The resource can mutate typed form data, run a before hook and then apply model setters or its write replacement. Related writes follow the record write. Events and after hooks observe the saved record, and the handler returns a redirect with feedback.

| Stage | Extension or result |
|---|---|
| Prepare data | `mutate_before_create`, `mutate_before_save` |
| Check before persistence | `before_create`, `before_save` |
| Persist | Model setters, `create_record` or `save_record` |
| Related values | Many-to-many synchronization and has-many writes |
| Notify application code | `RecordCreated`, changed `RecordUpdated` |
| Complete | `after_create`, `after_save`, redirect and toasts |

A failure stops later stages. Validation errors don't become model writes. A hook returning an error refuses the operation rather than continuing with a partially accepted form.

## Transaction boundaries

Panel write defaults can wrap operations in database transactions, and resources can choose their own setting. Versioned saves, relationship writes that must remain atomic and lock-dependent checks impose transactions where needed.

A version comparison needs a locked row inside its transaction. Without that boundary, two saves could compare the same version and both succeed. A has-many repeater similarly needs the parent and child changes to succeed together.

Transactions protect database changes on their connection. They cannot roll back a remote API call or a delivered email. Put external effects after commit or in queued work with an appropriate retry design.

A bulk operation has per-record outcomes. It isn't one promise that every selected row succeeds or that all rows roll back together.

## Version tokens and stale edits

An Edit response can carry the record version loaded with its values. The next save compares that version with the stored record. A mismatch returns conflict data so the browser can show current values and help the user resolve the edit.

The response uses a redirect and flash data rather than appropriating Inertia's `409` version protocol. A stale save writes nothing through that attempt. Autosave has to respect the same comparison.

Version checks prevent accidental overwrites when the client supplies a version. They don't authorize a user and don't replace database constraints. See [Handle concurrent edits](../resources/stale-saves.md) for token choices and conflict behaviour.

## Hooks and write events

This resource illustrates a typed hook around an order write:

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


Write events include the actor, resource, key and changed fields. `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` let listeners observe resource operations. A listener marked `#[listener(at_dispatch)]` participates during dispatch and, when transactional, in the write's transaction.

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


Other listeners run after commit when the write has a transaction. Jobs inherit the hidden actor and panel context. A configured activity log consumes write events to show record history; emitting an event alone doesn't create an activity storage table.

The restocking illustration observes a status transition. A production stock workflow must also define its own repeat-operation and inventory rules. Event tests should assert the actual transition and the stored stock change.

## Why it works this way

Shared resource persistence avoids separate validation rules for each page shape. Replacing one write preserves the surrounding checks instead of forcing the application to reproduce them.

Per-record events and policies cost more than an unqualified bulk SQL statement, but they preserve the application's operation boundaries. Filament's lifecycle hooks provide a familiar extension point; Halogen couples its hooks to typed form data and model operations.

An after hook is not automatically a durable job. Choose the queue and after-commit boundary according to whether failure should refuse the database change or retry work separately.

## See also

- How-to: [Run code around a write](../resources/lifecycle-hooks.md)
- How-to: [Replace a write](../resources/replacing-writes.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
