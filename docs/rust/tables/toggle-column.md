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

`ToggleColumn` edits a non-null boolean through a switch in the record's row.

## Usage

Put the product's featured flag in the table and provide the same-named writable form field.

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

**Binds to:** `bool`. The column must have a corresponding form field participating in edit writes; otherwise the panel rejects it at boot.

**Compiles only on:** the `Boolean` value bound, satisfied by non-null `bool`.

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

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [On icon](#on_icon) | `on_icon` | `Icon` | Shows an icon in the thumb while on. |
| [Off icon](#off_icon) | `off_icon` | `Icon` | Shows an icon in the thumb while off. |
| [On color](#on_color) | `on_color` | `Color` | Colors the switch while on, `Primary` by default. |
| [Off color](#off_color) | `off_color` | `Color` | Colors the switch while off, `Gray` by default. |
| [Save before display](#without_optimistic) | `without_optimistic` | — | Moves the switch only once the server saved. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Disables the switch of the records it holds for, and refuses their writes. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |

Also use the shared [column options](column-basics.md).

## Look

### On icon [#on_icon]

Set the icon inside the switch's thumb while the value is true.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_icon)

### Off icon [#off_icon]

Set the icon inside the switch's thumb while the value is false.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_icon)

### On color [#on_color]

Choose the switch's enabled color with `on_color`. The default is the panel's primary color.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_color)

### Off color [#off_color]

Choose the switch's disabled color with `off_color`. The default is gray.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_color)

## Writing

### Save before display [#without_optimistic]

Call `without_optimistic()` to keep the saved value visible until the server accepts the write. The default displays the pending choice and restores the saved value after failure. Both paths use the form field's validation and the record's update policy.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ToggleColumn;
# fn main() {
ToggleColumn::new(Product::featured).without_optimistic();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Call `disabled_with` to disable the switch of each record that the closure holds for. The cell shows the record's value in a disabled switch, and the server refuses a write of that cell with `403`, as it checks the closure again on the record the write reaches. Here an archived product stays off the home page:

```rust,standalone_crate
# use app::models::{Product, ProductStatus};
# use halogen::table::ToggleColumn;
# fn main() {
ToggleColumn::new(Product::featured)
    .disabled_with(|product: &Product| product.status == ProductStatus::Archived);
# }
```

[Edit records in the table](editable-cells.md#where-cells-stay-read-only) lists the other places where a cell stays read-only.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.disabled_with)

## Sorting

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.sortable)

## Testing

Send `update_column` through the matching form field and check its saved value. Include denied, invalid and stale requests to verify that failures write nothing. [Test tables](../testing/tables.md) covers row versions and cell requests.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
