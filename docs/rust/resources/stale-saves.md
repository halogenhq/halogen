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

Read [The life of a write](../concepts/writes.md). Version checks are enabled by default; an integer counter avoids timestamp precision limits.

## Add a save counter

Create a defaulted integer column:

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

Add the model field and select it as the resource version:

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

Resource saves increment it, including replacement saves. Keep it out of editable fields and increment it in writes made outside the panel too.

Without a declared counter, the token uses `updated_at`, then a hash of the edit projection. Timestamp precision can miss close writes; a projection hash doesn't observe columns absent from that projection. Has-many form data contributes to tokens so related changes can invalidate a save.

## Resolve competing edits

Edit submits its received version. A versioned update compares it while holding the write lock. A mismatch leaves values and relationships untouched and emits no write event.

The form merges uncontested changes. For fields both writers changed, **Someone else saved this record** offers **Keep mine** and **Take theirs**. **Keep editing** returns to the form. A retry uses the refreshed version and may conflict again if another write intervenes.

A request omitting the version doesn't receive this check. Include the token when building custom update clients.

## Cover other edit paths

Simple-resource modals, manager modals, record pages and section saves also carry versions. A conflicting autosave opens the merge dialog. A restored draft with a different version is discarded.

Custom actions opt in with `requires_version()`. A mismatch stops before their handler and produces a danger message. Store-backed resources compare their external tokens in `update`; a store without a token gets an edit-projection hash check before the call.

## Choose last-write-wins explicitly

`without_version_check` omits update checks and action version tokens. It can't accompany `version`:

```text
`version` names the column that versions the records, which `without_version_check` doesn't check: remove one of them
```

Use it only for data where overwritten edits are acceptable. Model version updates use transactions; database locks retain the comparison boundary through the write.

## Test conflicting requests

Read Edit's `record.version` and submit it twice:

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

The second request carries conflict data after the first changes storage. Assert that its attempted value didn't overwrite the first write, not only that a conflict prop exists.


## See also

- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
