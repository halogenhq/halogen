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

`CheckboxColumn` edits a non-null boolean through a checkbox in the record's row.

## Usage

Expose the featured flag with a checkbox and retain its writable form field.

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

```text
ProductResource's CheckboxColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

**Binds to:** `bool`. Other value types fail the boolean bound. A same-named form field must participate in edit writes.

**Compiles only on:** the `Boolean` value bound, satisfied by non-null `bool`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Save before display](#without_optimistic) | `without_optimistic` | — | Changes the box only once the server saved. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Disables the checkbox of the records it holds for, and refuses their writes. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |

Also use the shared [column options](column-basics.md).

## Writing

### Save before display [#without_optimistic]

Call `without_optimistic()` to keep the saved value visible until the server accepts the write. The default displays the pending choice and restores the saved value after failure. Both paths use the form field's validation and the record's update policy.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::CheckboxColumn;
# fn main() {
CheckboxColumn::new(Product::featured).without_optimistic();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Call `disabled_with` to disable the checkbox of each record that the closure holds for. The cell shows the record's value in a disabled checkbox, and the server refuses a write of that cell with `403`, as it checks the closure again on the record the write reaches. Here a draft, which the store doesn't show, can't be featured:

```rust,standalone_crate
# use app::models::{Product, ProductStatus};
# use halogen::table::CheckboxColumn;
# fn main() {
CheckboxColumn::new(Product::featured)
    .disabled_with(|product: &Product| product.status == ProductStatus::Draft);
# }
```

[Edit records in the table](editable-cells.md#where-cells-stay-read-only) lists the other places where a cell stays read-only.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.disabled_with)

## Sorting

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.sortable)

## Testing

Send `update_column` through the matching form field and check its saved value. Include denied, invalid and stale requests to verify that failures write nothing. [Test tables](../testing/tables.md) covers row versions and cell requests.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
