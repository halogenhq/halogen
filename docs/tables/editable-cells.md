---
title: Edit records in the table
description: Edit individual record values from table cells under the form rules, record policy and version check.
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

Let catalog admins change product flags, statuses and stock counts directly in the list.

Before you start: [Create a resource](../resources/create-a-resource.md) whose form edits the columns you want to expose in cells.

## Add editable columns

Use [`ToggleColumn`](toggle-column.md) or [`CheckboxColumn`](checkbox-column.md) for a boolean, [`SelectColumn`](select-column.md) for an option, and [`TextInputColumn`](text-input-column.md) for text, numbers, decimals or IP addresses:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A list of products with a stock input followed by units, a status select on Active, and a Featured switch with an amber star when on."}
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

Switches and checkboxes save on change; selects save on selection. Inputs save changed text on blur or Enter, and Escape restores the record's value. Clearing a nullable input writes `NULL`.

## What guards a cell's write

Each cell sends `PATCH /admin/products/{product}/columns/{column}` through the form field with the same name. The write checks:

- the record policy's `update` ability;
- the field's rules, `visible_for` and `editable_for`, described in [Control who sees and changes a field](../forms/field-authorization.md);
- the save's [hooks](../resources/lifecycle-hooks.md) and write events;
- the row version loaded with the list, described in [Handle concurrent edits](../resources/stale-saves.md).

The field must participate in edit-page writes. A missing or unwritable field fails at boot:

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

Editable columns are also rejected on [nested resources](../resources/nested-resources.md). A select accepts only enabled options; an invalid status returns "The selected status is invalid."

## What the user sees

Cells display optimistic values while the request runs. A successful save shows "Product saved" with the record title and reloads that row. A failure restores the cell and announces the error:

- Validation errors appear beneath the control.
- A stale row shows "The product changed since you opened it." and refreshes the record.
- A policy denial returns `403`.

Use `without_optimistic()` to wait for the server response before displaying the chosen value:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
SelectColumn::new(Product::status).enum_options().without_optimistic()
# ,)) }
# fn main() {}
```

Cell writes wait for requests in flight. Their toasts have no **Undo**. For changes that need an undo operation, use an action as described in [Let users undo](../actions/undo.md).

## Where cells stay read-only

Controls use the column header as their accessible name. Their clicks do not open, select or expand the row.

Controls are disabled when the record's `update` ability denies the write, when the table is [read-only](layout.md#make-a-table-read-only-for-some-users), or when embedded in a [table widget](../dashboards-and-widgets/table-widgets.md) or [relation manager](../resources/relation-managers.md).

## Test a cell's write

Use `update_column` to send the cell request:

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
