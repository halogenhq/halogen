---
title: ToggleColumn
description: An editable table column that shows a boolean as a switch, which writes the record when the user flips it.
type: reference
related:
  - tables/editable-cells
  - tables/checkbox-column
  - forms/toggle
  - testing/tables
prerequisites:
  - tables
filament: ToggleColumn
preview: A list of products with an On the home page column of toggles, the first one switched on.
---

`ToggleColumn` is an editable table column: it shows a `bool` as a switch in each row, and flipping the switch writes the record.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn, ToggleColumn};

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
            Toggle::new(Product::featured).helper_text("Shown on the store's home page."),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            ToggleColumn::new(Product::featured).label("On the home page"),
        ))
    }
}
# fn main() {}
```

An admin puts a product on the store's home page from the list, without opening it. The switch writes through the form's `Toggle` of the same column, as the edit page's save of that one field: the policy's `update` for the product, the field's rules and its `editable_by`, the save's hooks and write events, and the row's version all apply. The switch moves at once and the toast "Product saved" confirms the write, with the product's name below it. A write that fails puts the switch back. The staff, whom `ProductPolicy::update` refuses, see the switch disabled.

[Edit records in the table](editable-cells.md) explains the write, its errors and its conflicts for every editable column.

**Binds to:** `bool`.

**Compiles only on a `bool` column.** A nullable flag has three states, which a switch can't show:

<details>
<summary>A <code>ToggleColumn</code> on a column that isn't <code>bool</code></summary>

```text
error[E0277]: a boolean component can't show a column of type `std::option::Option<laravel::time::Timestamp>`
  --> src/admin/resources/orders.rs:16:24
   |
16 |         table.columns((ToggleColumn::new(Order::shipped_at),))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't `bool`
   |
   = help: the trait `halogen::Boolean` is not implemented for `std::option::Option<laravel::time::Timestamp>`
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

**Fails at boot without its field.** The form must have a field of the column's name that its edit page writes. Without one, the panel refuses to boot with:

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`on_icon`](#on_icon) | `Icon` | Shows an icon in the thumb while on |
| [`off_icon`](#off_icon) | `Icon` | Shows an icon in the thumb while off |
| [`on_color`](#on_color) | `Color` | Colors the switch while on, `Primary` by default |
| [`off_color`](#off_color) | `Color` | Colors the switch while off, `Gray` by default |
| [`without_optimistic`](#without_optimistic) | | Moves the switch only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |

`ToggleColumn` also takes every [column option](column-basics.md).

## Look

### `on_icon`

Shows an icon in the switch's thumb while it is on.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ToggleColumn;
# use halogen::{Color, Icon};
# fn main() {
ToggleColumn::new(Product::featured)
    .on_icon(Icon::Star)
    .on_color(Color::Warning)
    .off_icon(Icon::EyeOff);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_icon)

### `off_icon`

Shows an icon in the switch's thumb while it is off. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_icon)

### `on_color`

Colors the switch while it is on, with one of the panel's [colors](../panels/colors.md). It is `Color::Primary` unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_color)

### `off_color`

Colors the switch while it is off. It is `Color::Gray` unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_color)

## Writing

### `without_optimistic`

Moves the switch only once the server has saved the record, rather than at once. A write that sends an email, or one whose failure the user mustn't miss, reads better this way.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ToggleColumn;
# fn main() {
ToggleColumn::new(Product::featured).without_optimistic();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.without_optimistic)

## Sorting

### `sortable`

Lets users sort the list by the column, `false` before `true` in ascending order. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.sortable)

## Testing

`update_column` sends the write that flipping the switch sends, to the resource's column route, `PATCH /admin/products/{key}/columns/featured`:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_features_a_product_from_the_list(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    let product = Product::factory().create().await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
        .acting_as(&admin)
        .from("/admin/products")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Product saved");
    assert!(Product::find_or_fail(product.id).await?.featured);

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, false)
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the versions that a write sends, and the conflicts they catch.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`CheckboxColumn`](checkbox-column.md), the same write as a checkbox
- Reference: [`Toggle`](../forms/toggle.md), the field the column writes through
- Testing: [Test tables](../testing/tables.md)
- [`ToggleColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html)
