---
title: Handle concurrent edits
description: How a save that another save overtook writes nothing, how the user merges the two in the conflict dialog, and how to count saves exactly.
type: how-to
related:
  - core-concepts/writes
  - forms/drafts-and-autosave
  - actions/write-an-action
  - testing/resources
prerequisites:
  - core-concepts/writes
---

Two of the team open the same order, one changes its notes and the other its status, and neither save erases the other's change.

Before you start: this happens for every resource with no code of yours. This page explains what the user sees, and how to make the check exact.

## What happens on every save

The edit page's record carries a version, which the save sends back. The update locks the record's row and compares the two. When another save changed the record in between, the update writes nothing. The edit page then takes the record's current values into the form and opens the conflict dialog:

- its heading reads **Someone else saved this record**;
- the other save's changes to the fields the user didn't touch are already in the form;
- for each field both of them changed, the user picks **Keep mine** or **Take theirs**, or **Keep editing** to close the dialog and decide in the form.

The next save sends the version the dialog brought, so it goes through unless a third save came first. The stale save writes nothing at all: no field, no relationship, no event, no hook after the write.

## Count the saves

The version is, in order of preference:

1. an integer column that `version = ..` names, and that every save increments;
2. the model's `updated_at`;
3. a hash of the edit page's record, which misses changes to the columns the form doesn't show.

`updated_at` misses two saves within the same second, so an order the team works on together counts its saves. Add the column with a default of 0:

```rust,standalone_crate {title="database/migrations/2026_12_10_004001_add_lock_version_to_orders_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.big_integer("lock_version").default(0);
        })
        .await
}
# fn main() {}
```

Give the model the field, `#[default] pub lock_version: i64`, and name it in the resource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    version = Order::lock_version
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

Every save of the resource increments the column, including a [replaced write's](replacing-writes.md). Keep it out of the form: the panel writes it. Your own code that updates an order outside the panel should increment it too, so the panel sees that write.

## Where the version travels

Every save of a record carries its version, not only the edit page's:

- a [simple resource's](simple-resources.md) or a [relation manager's](relation-managers.md) edit modal;
- a [record page](record-pages.md) and a section that saves alone;
- an [autosave](../forms/drafts-and-autosave.md), which an earlier save overtook, opens the same dialog;
- the run of an action that calls `requires_version()`, which stops before `handle` when the record changed since the page showed it, with a danger toast in the model's label: "The order changed since you opened it."

Restored [drafts](../forms/drafts-and-autosave.md) of a form are dropped when the record's version has changed since they were kept, so a draft never revives values that a later save replaced.

A save that sends no version, such as a script's request, isn't checked.

## Turn the check off

`without_version_check` saves whatever the record holds by then, last write wins. It also removes the version from the resource's actions, so `requires_version()` checks nothing there. `version` and `without_version_check` together fail to compile:

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Turn it off only for a resource that one person edits at a time, where the dialog would never show and a lost update can't happen.

## How it holds on every database

An update that carries a version always runs in a transaction, which keeps the row locked until the write ends, so the check holds on PostgreSQL, MySQL, MariaDB and SQLite. SQLite has no row locks, so each of the panel's write transactions takes the database's write lock before it reads. Of two saves at the same moment, one waits for the other, and the second finds the record changed rather than failing as busy.

A resource over a [record store](record-stores.md) gets its versions from the store, which compares them in its own `update`, and falls back to a hash of the edit page's record when the store gives none.

## Test a conflict

The edit page's props hold the version as `record.version`. Send it back with the update's data through `version`, and the second save from the same version redirects to the edit page with the conflict in its flash:

```rust,no_run,test_harness {title="tests/conflicts.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

/// The edit form's values for `order`, with `notes`.
fn edit_of(order: &Order, notes: &str) -> FormData<Order> {
    FormData::new()
        .set(Order::number, order.number.clone())
        .set(Order::customer_id, order.customer_id)
        .set(Order::total, order.total.clone())
        .set(Order::shipping_country, order.shipping_country.clone())
        .set(Order::placed_at, order.placed_at)
        .set(Order::status, OrderStatus::Pending)
        .set(Order::notes, Some(notes.to_owned()))
}

#[laravel::test]
async fn a_save_another_save_overtook_writes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let olivia = User::factory().create().await?;
    let sam = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let edit = app.halogen::<User>().edit_url::<OrderResource>(&order.number);
    let opened = app
        .halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&sam)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the edit page's record has a version");

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            edit_of(&order, "Gift wrap").version(opened.clone()),
        )
        .acting_as(&olivia)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            edit_of(&order, "Leave at the door").version(opened),
        )
        .acting_as(&sam)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.notes", "Gift wrap");
    assert_eq!(Order::find_or_fail(order.id).await?.notes.as_deref(), Some("Gift wrap"));
    Ok(())
}
```

More on the panel's test requests in [Test resource pages and writes](../testing/resources.md).

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md#arguments)
- Testing: [Test resource pages and writes](../testing/resources.md)
