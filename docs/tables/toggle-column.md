---
title: ToggleColumn
description: Edit a boolean record value through a table switch and the matching form field.
type: reference
related:
  - tables/editable-cells
  - tables/checkbox-column
  - forms/toggle
  - testing/tables
prerequisites:
  - tables
filament: ToggleColumn
---

`ToggleColumn` edits a boolean value with an on/off switch in each row.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A list of products with an On the home page column of toggles, the first one switched on."}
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

The switch lets catalog admins feature a product without opening its edit page. It displays changes optimistically, confirms successful saves with a toast and restores the value on failure. Staff see disabled switches under Shop's product policy.

[Edit records in the table](editable-cells.md) explains the form rules, authorization and version checks shared by editable columns.

**Binds to:** `bool`.

**Compiles only on:** non-null booleans. A nullable value needs a control that can represent its third state.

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

The form must contain a same-named field writable on edit. Otherwise boot fails:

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

`ToggleColumn` also accepts the shared [column options](column-basics.md).

## Look

### `on_icon`

Displays an icon in the switch thumb while the value is on.

```rust,standalone_crate {preview="A Featured column of switches, the headphones' on with an amber star and the earbuds' off with a crossed-out eye."}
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

Displays an icon in the thumb while the value is off.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_icon)

### `on_color`

Sets the active switch color. The default is `Color::Primary`; see panel [colors](../panels/colors.md).

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_color)

### `off_color`

Sets the inactive switch color. The default is `Color::Gray`.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_color)

## Writing

### `without_optimistic`

Waits for the save response before moving the switch.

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

Enables sorting by the stored boolean. Ascending order puts `false` before `true`. [Sort a table](sort.md) describes sort levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.sortable)

## Testing

Use `update_column` to send the request made by the switch, `PATCH /admin/products/{key}/columns/featured`. Assert both the response and persisted value. [Test tables](../testing/tables.md) covers version checks and conflicts.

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

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`CheckboxColumn`](checkbox-column.md), the same write as a checkbox
- Reference: [`Toggle`](../forms/toggle.md), the field the column writes through
- Testing: [Test tables](../testing/tables.md)
- [`ToggleColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html)
