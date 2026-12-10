---
title: CheckboxColumn
description: Edit a boolean record value through a table checkbox and the matching form field.
type: reference
related:
  - tables/editable-cells
  - tables/toggle-column
  - forms/checkbox
  - testing/tables
prerequisites:
  - tables
filament: CheckboxColumn
---

`CheckboxColumn` edits a boolean value with a checkbox in each row.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A list of products with a Featured column of checkboxes, the first one checked."}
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

Checking or clearing the box saves through the form field for the same column. It displays the change optimistically and restores the value on failure. Users denied update access see a disabled control.

[`ToggleColumn`](toggle-column.md) performs the same write with a switch. [Edit records in the table](editable-cells.md) explains shared authorization, validation and conflict handling.

**Binds to:** `bool`.

**Compiles only on:** non-null booleans, with the [boolean type error](toggle-column.md#usage) on unsupported values.

The form must contain a field with the same name that participates in edit writes. Otherwise boot fails:

```text
ProductResource's CheckboxColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`without_optimistic`](#without_optimistic) | | Changes the box only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |

`CheckboxColumn` also accepts the shared [column options](column-basics.md). The column header supplies each checkbox's accessible name.

## Writing

### `without_optimistic`

Waits for a successful server response before displaying the changed value.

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

Enables sorting by the boolean value, with `false` before `true` ascending. [Sort a table](sort.md) explains additional levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.sortable)

## Testing

Send the cell request with `update_column`. A denied update returns `403` without changing the record. [Test tables](../testing/tables.md) covers version arguments.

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

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`ToggleColumn`](toggle-column.md)
- Reference: [`Checkbox`](../forms/checkbox.md), the field the column writes through
- Testing: [Test tables](../testing/tables.md)
- [`CheckboxColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html)
