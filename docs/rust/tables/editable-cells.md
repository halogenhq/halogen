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
  - concepts/writes
filament: Editable columns
---

Let catalog admins update a flag, status or stock value while staying in the product list.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Add editable columns

Keep a writable form field for every editable table column. Use a ToggleColumn or CheckboxColumn for booleans, SelectColumn for choices and TextInputColumn for scalar input.

Switches and checkboxes save on change; selects save on selection. Inputs save changed text on blur or Enter. Escape restores the loaded value. Clearing a nullable input writes null.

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

## What guards a cell's write

A cell sends `PATCH /admin/products/{product}/columns/{column}`. The server checks the record's update policy, the matching field's access and validation, the column's [`disabled_with`](#where-cells-stay-read-only) on the record, write hooks and events, and the loaded row version. A missing or unwritable form field fails boot. Nested resources reject editable columns. Disabled or invalid choices produce a validation error.

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## What the user sees

The cell shows its pending value optimistically. A successful write shows a saved toast and reloads the list's rows with their versions. Validation failure restores the value and shows the error beneath the control. A stale row reports that the record changed and refreshes it; a policy denial returns `403`.

On a list that [scrolls without a pager](pagination.md#scroll-without-a-pager), the write reloads the written row alone and puts it in its place. The pages the user scrolled through stay loaded, and the address bar keeps the list's URL. The server's redirect names the record in the query string's `row`, and the reload reads that record's row whatever the list's search, filters and tab. A record that the write moved out of the open tab keeps its row, with its saved value, until the next visit.

Call `without_optimistic()` to display the chosen value only after acceptance. Cell requests wait for in-flight requests. Their toasts have no Undo; use an undoable action when the workflow needs reversal.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
SelectColumn::new(Product::status).enum_options().without_optimistic()
# ,)) }
# fn main() {}
```

## Where cells stay read-only

The column header supplies the control's accessible name. Control interactions don't open, select or expand a row. Denied update access, a read-only table, table widgets and relation managers disable these controls.

Call `disabled_with` to disable a column's cells for some records alone. The closure takes the record and runs on the server over each row the list reads, which disables that cell's control and shows the record's value in it. It runs again over the record that a write reaches, inside the write's transaction, so a write of that cell answers `403` and writes nothing. Here an order's status stays as it is once the order has shipped:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
SelectColumn::new(Order::status)
    .enum_options()
    .disabled_with(|order: &Order| order.shipped_at.is_some())
# ,)) }
# fn main() {}
```

## Test a cell's write

Send `update_column` with a value accepted by the field. Check the stored record after success and after a denied, invalid or stale write. [Test tables](../testing/tables.md) explains version arguments.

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

- Reference: [ToggleColumn](toggle-column.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
