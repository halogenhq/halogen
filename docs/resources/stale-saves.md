---
title: Handle concurrent edits
description: Check record versions before updates, resolve conflicting fields, and use an integer counter for concurrent edits.
type: how-to
related:
  - core-concepts/writes
  - forms/drafts-and-autosave
  - actions/write-an-action
  - testing/resources
prerequisites:
  - core-concepts/writes
---

Protect a record from overlapping edits and let the user resolve competing field values before saving again.

Before you start: resources check versions by default. Add an integer version column when timestamp precision isn't sufficient for your records.

## Count the saves

Create a counter with a default value:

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

Add `#[default] pub lock_version: i64` to the model and select it on the resource:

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

Resource saves increment this counter, including [replacement saves](replacing-writes.md). Keep it out of the form. Application writes outside the panel must increment it too.

Without an explicit counter, the token uses `updated_at`, then falls back to a hash of the edit projection. Timestamp checks can miss writes within their precision; the hash doesn't observe columns absent from that projection.

## What happens on every save

Edit sends the version it received with the record. The update locks the row and compares the token before writing. A mismatch leaves fields and relationships untouched and dispatches no write event.

The form takes uncontested changes from the stored record. For fields both writers changed, **Someone else saved this record** offers **Keep mine** and **Take theirs**. **Keep editing** closes the dialog so the user can decide in the form.

The next save uses the refreshed version and can encounter another conflict if the record changes again.

## Where the version travels

[Simple-resource](simple-resources.md) and [relation-manager](relation-managers.md) edit modals, [record pages](record-pages.md) and section saves carry versions too. A conflicting [autosave](../forms/drafts-and-autosave.md) opens the merge dialog. Restored drafts are discarded if their stored version differs from the record's.

Actions opt into this check with `requires_version()`. A mismatch stops before `handle` and produces a danger toast such as "The order changed since you opened it."

An update request that omits a version doesn't receive a version check.

## Turn the check off

`without_version_check` permits last-write-wins updates and removes version tokens used by actions. It can't be combined with `version`:

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Use this opt-out only when accepting overwritten edits is appropriate for the resource.

## How it holds on every database

Version-checked model updates run in transactions that retain their locks through the write. PostgreSQL, MySQL and MariaDB use row locks. SQLite write transactions obtain the write lock before reading, so concurrent writers serialize before comparing versions.

A [record store](record-stores.md) compares its own tokens in `update`. If it supplies none, Halogen checks a hash of the edit projection before calling it.

## Test a conflict

Read `record.version` from Edit props and send it as `version` with both updates. The second request redirects with conflict data:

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

[Test resource pages and writes](../testing/resources.md) describes the typed request helpers.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md#arguments)
- Testing: [Test resource pages and writes](../testing/resources.md)
