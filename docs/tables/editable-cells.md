---
title: Edit records in the table
description: Let users change a value in its cell with a toggle, a checkbox, a select or an input, guarded by the same policy, rules and version check as the edit page.
type: how-to
related:
  - tables/toggle-column
  - tables/select-column
  - tables/text-input-column
  - resources/stale-saves
  - testing/tables
prerequisites:
  - core-concepts/writes
filament: Editable columns
---

Let an admin feature a product, change its status or correct its stock from the products list, without opening each product.

Before you start: a resource whose form edits the columns you want to edit in the list, as in [Create a resource](../resources/create-a-resource.md).

## Add editable columns

Four columns draw a control in each cell that writes the record: [`ToggleColumn`](toggle-column.md) and [`CheckboxColumn`](checkbox-column.md) write a `bool`, [`SelectColumn`](select-column.md) writes one of its options, and [`TextInputColumn`](text-input-column.md) writes text, a number, a `Decimal` or an IP address:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput, Toggle};
use halogen::table::{SelectColumn, Table, TextColumn, TextInputColumn, ToggleColumn};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
            Select::new(Product::status).enum_options().required(),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextInputColumn::new(Product::stock).suffix("units").width("8rem"),
            SelectColumn::new(Product::status).enum_options(),
            ToggleColumn::new(Product::featured)
                .on_icon(Icon::Star)
                .on_color(Color::Warning),
        ))
    }
}
# fn main() {}
```

A toggle and a checkbox write as they change. A select writes the option the user picks. An input writes when the user leaves it or presses Enter, if the text changed, and Escape puts the record's value back. A number input asks for a number, and an empty input writes `NULL` on a nullable column.

## What guards a cell's write

A cell writes through the resource's form field of the same name, with `PATCH /admin/products/{product}/columns/{column}`. The write is the edit page's save of that one field, so everything that guards the edit page guards the cell:

- the policy's `update` for the record: here only an admin changes the catalog, and a member of the staff sees the controls disabled;
- the field's rules, its `visible_to` and its `editable_by` (see [Control who sees and changes a field](../forms/field-authorization.md));
- the [hooks](../resources/lifecycle-hooks.md) and the write events of a save;
- the record's version: the row carries the version the list loaded, and a write over a change made since then writes nothing (see [Handle concurrent edits](../resources/stale-saves.md)).

The form must therefore have a field of the column's name that its edit page writes, or the panel refuses to boot and names the column:

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

A [nested resource](../resources/nested-resources.md) edits its records on their own pages, so an editable column in its table stops the boot too. A select's value must be one of its options, or the server refuses it with "The selected status is invalid.", as it refuses any value that isn't an option.

## What the user sees

The value the user picks shows at once while the write is under way, and a toast confirms the save, "Product saved" above the record's title. After the write, the list reloads the written row alone. A write that fails rolls the cell back and screen readers hear why:

- a value that the field's rules refuse shows their error under the control;
- a record that changed since the list loaded brings the toast "The product changed since you opened it." and shows the record as it stands;
- a policy that denies the write answers `403`.

`without_optimistic()` on the column shows the value only once the server has saved it, for a write whose outcome the user should wait for:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
SelectColumn::new(Product::status).enum_options().without_optimistic()
# ,)) }
# fn main() {}
```

A cell's write waits for the requests in flight, as every write in the panel does, so it never overtakes a save. Its toast has no **Undo**: the previous value is one click away in the cell itself. A change that needs an undo is an action's job, as [Let users undo](../actions/undo.md) shows.

## Where cells stay read-only

Each control is named by its column's header for screen readers, and keeps its own clicks: an editable column never carries the row's link, and a click on its control never opens, selects or expands the row. The control shows its value disabled where the user can't write it:

- on a row whose record the policy's `update` refuses;
- in a [read-only table](layout.md#make-a-table-read-only-for-some-users);
- in the tables that other pages embed, a [table widget's](../dashboards-and-widgets/table-widgets.md) and a [relation manager's](../resources/relation-managers.md).

## Test a cell's write

`update_column` sends a cell's write as the user would:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_can_not_feature_a_product(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

## See also

- Reference: [`ToggleColumn`](toggle-column.md), [`SelectColumn`](select-column.md), [`TextInputColumn`](text-input-column.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Guide: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test tables](../testing/tables.md)
