---
title: CheckboxColumn
description: An editable table column that shows a boolean as a checkbox, which writes the record when the user checks or clears it.
type: reference
related:
  - tables/editable-cells
  - tables/toggle-column
  - forms/checkbox
  - testing/tables
prerequisites:
  - tables
filament: CheckboxColumn
preview: A list of products with a Featured column of checkboxes, the first one checked.
---

`CheckboxColumn` is an editable table column: it shows a `bool` as a checkbox in each row, and checking or clearing the box writes the record.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Checkbox, Form, TextInput};
use halogen::table::{CheckboxColumn, Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Checkbox::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            CheckboxColumn::new(Product::featured).label("Featured"),
        ))
    }
}
# fn main() {}
```

The checkbox writes through the form's field of the same column, as the edit page's save of that one field, under the same checks: the policy's `update`, the field's rules and `editable_by`, the save's hooks and events, and the row's version. The box changes at once, the toast "Product saved" confirms the write, and a write that fails puts the box back. Where the policy refuses the update, as it does the staff, the box shows disabled.

A checkbox and a [`ToggleColumn`](toggle-column.md) write the same way. A checkbox takes less room and reads as a list of choices, which suits a column of many checks; a switch reads as a setting that takes effect.

[Edit records in the table](editable-cells.md) explains the write, its errors and its conflicts for every editable column.

**Binds to:** `bool`.

**Compiles only on a `bool` column**, with the same error as [`ToggleColumn`](toggle-column.md#usage): "a boolean component can't show a column of type …".

**Fails at boot without its field.** The form must have a field of the column's name that its edit page writes, here the `Checkbox` of `featured`, or the panel refuses to boot with:

```text
ProductResource's CheckboxColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`without_optimistic`](#without_optimistic) | | Changes the box only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |

`CheckboxColumn` also takes every [column option](column-basics.md). Screen readers name each checkbox by the column's header.

## Writing

### `without_optimistic`

Changes the box only once the server has saved the record, rather than at once.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::CheckboxColumn;
# fn main() {
CheckboxColumn::new(Product::featured).without_optimistic();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.without_optimistic)

## Sorting

### `sortable`

Lets users sort the list by the column, `false` before `true` in ascending order. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.sortable)

## Testing

`update_column` sends the write that checking the box sends. A user whom the policy refuses gets a `403`, and the record stays as it was:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_staff_cant_feature_a_product(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
        .acting_as(&staff)
        .await
        .assert_forbidden();
    assert!(!Product::find_or_fail(product.id).await?.featured);
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the versions a write sends.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`ToggleColumn`](toggle-column.md)
- Reference: [`Checkbox`](../forms/checkbox.md), the field the column writes through
- Testing: [Test tables](../testing/tables.md)
- [`CheckboxColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html)
