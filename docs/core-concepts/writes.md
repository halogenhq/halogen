---
title: The life of a write
description: The steps every create, update and delete goes through in a panel, from the policy and validation to hooks, transactions, version tokens, write events and the activity log.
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

A record changes in a panel in many ways: a create or edit page, a simple resource's modal, an editable cell, an action, an import, a relation manager, an AI client or an API call. Each of them goes through the same steps, in the same order, so a rule you put in one place holds for all of them. This page lists those steps and explains the guarantees around them: transactions, version tokens and write events.

## The steps of a create or an update

When a member of Shop's staff saves an order, the panel:

1. **Authorizes the write.** The policy's `create`, or `update` of the record as it is stored. An update then refuses a record whose form is locked.
2. **Checks the version.** An update locks the record's row and compares the version the page loaded with the stored one. If another save came first, it writes nothing (see [Version tokens](#version-tokens)).
3. **Validates the input.** Each field decodes its value as its column's type and runs its rules, then the resource's `rules`. A relationship field's choice must be among the related resource's scoped records. Uploads are stored.
4. **Lets the resource change the data.** `mutate_before_create` or `mutate_before_save` can rework the form's values as a whole, through a `FormData` typed by column.
5. **Runs the `before_*` hook.** `before_create(user)` or `before_save(record, user)` is where a write is refused, with a message.
6. **Writes the record.** The model's setters write each field the page shows and the user may change, so the model's own hooks run as for any write. A resource can replace this one step with `create_using` or `save_using`. In a panel with tenants, the write stamps the request's tenant and checks that the tenant owns what it wrote.
7. **Syncs relationships** that the form edits, such as a many-to-many field.
8. **Dispatches its event,** `RecordCreated` or `RecordUpdated`, with what changed.
9. **Runs the `after_*` hook** with the saved record.
10. **Answers** with a redirect to the page the resource chooses and a toast.

A delete runs `before_delete`, deletes the record through the model, the resource's `delete_using` or into the trash, dispatches `RecordDeleted`, and runs `after_delete`. A bulk delete runs these steps for each record, and skips the records whose policy or `before_delete` refuses them.

An action's run follows the same shape: it authorizes with its own `authorize`, validates its typed input, runs its `handle`, and dispatches `ActionRan`, or `BulkActionRan` for each record of a bulk run.

## Hooks refuse and follow up

A hook returns `laravel::Result<()>` and may be `async`. An error stops the write, rolls back its transaction when it has one, and returns the user to the form with the message in a toast and their input in place. Shop keeps a shipped order on the books:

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

A `before_*` hook is where a write is refused; an `after_*` hook is where work that needs the saved record goes. A rule about the values a user may write belongs in `rules`, so it shows on the field like any validation error. [Run code before and after a write](../resources/lifecycle-hooks.md) covers each hook.

## Transactions

`Panel::database_transactions()` runs each write of the panel in one database transaction, with its hooks, its relationship syncs, its replaced write, the tenant check and the listeners that run at dispatch. An error anywhere rolls the whole write back. A resource can decide for itself with `database_transactions = false` or `true`, for instance when an `after_create` hook sends mail that mustn't wait on the transaction.

Some writes run in a transaction whatever the setting, because their guarantees depend on it: an update that checks a version, a save that syncs a many-to-many field or writes a has-many repeater's records, and every update of a resource whose form can lock or holds a tree.

## Version tokens

Two people editing one order never silently overwrite each other. The edit page carries the record's version, and the save sends it back. The update locks the row, compares, and writes nothing when the record changed in between. The form then takes the stored values and asks, for each field that both sides changed, which value to keep.

The version is, in order of preference:

1. an integer column that the resource's `version` argument names, which every save increments;
2. the model's `updated_at`;
3. a hash of the record as the page loaded it, which misses changes to columns the form doesn't show.

`updated_at` can miss two saves within the same second; a counter can't. Every other save of a record sends the version too: a modal, an autosave, a section that saves alone, an action that requires the version. On SQLite, which has no row locks, each write transaction takes the database's write lock first, so the second of two saves finds the record changed rather than failing as busy. [Handle concurrent edits](../resources/stale-saves.md) shows the merge.

## Write events

Every write dispatches one event from `halogen::events`: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` or `BulkActionRan`. An event holds the panel's path, the resource's slug, the record's key, the acting user's key, and each changed field with its value before and after. An update that changes nothing dispatches nothing. A `PasswordHash` or `Encrypted` value, or one the model doesn't serialize, reads `[redacted]`.

A listener marked `#[listener(at_dispatch)]` runs inside the write's transaction, so what it stores commits or rolls back with the write. Shop puts a cancelled order's items back in stock in the same transaction that cancels it:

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

Every other listener runs after the transaction commits. A job that a hook dispatches learns who wrote and in which panel from the hidden context values `halogen::events::ACTOR` and `PANEL`.

## The activity log and the origin

A panel with `activity_log` records each write event, with the tenant it ran under, and shows a record's history as a timeline with diffs. Each event also carries its origin: the panel's own pages, an MCP client with its token or OAuth client, the HTTP API, or the panel's assistant. The timeline reads "Olivia Martin via Claude" for a change an AI client made on her behalf. [Keep an activity log](../realtime-and-collaboration/activity-log.md) sets it up.

## The same path for every door

The steps above aren't the edit page's: they are the resource's. A simple resource's modal, an editable cell, a relation manager's create, an import's rows, an MCP tool call and an API request each run them, with the same policy, validation, hooks, transaction, version check and events. A replaced write replaces step 6 alone, so nothing can skip the steps around it. [One panel, three doors](three-doors.md) shows how the MCP server and the HTTP API reach the same handlers.

## Why it works this way

**One path, so a rule holds everywhere.** A check placed in `before_save` holds whether the record changes on its edit page, in a modal or through an AI client, because they all call it. A second write path for imports or the API would be one more place to forget it.

**Events inside the transaction.** An audit row or a stock adjustment that commits without its write, or a write that commits without its audit row, is worse than neither. Laravel for Rust's `at_dispatch` listeners let a write and its consequences commit together. Instance writes, one record at a time, are what make the events possible: a bulk query write would change rows without dispatching anything, so the panel's bulk actions write each record on its own.

**Stale saves on by default.** Filament keeps the last write and drops the first without a word. Halogen compares versions on every save, and answers a conflict with a redirect and a merge rather than an error status, because Inertia reserves `409` for its own version checks.

The cost is work per record: a bulk action over 500 orders loads, authorizes and writes 500 records and dispatches 500 events, where one `UPDATE` would have changed them all.

## See also

- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- How-to: [Replace a write](../resources/replacing-writes.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
