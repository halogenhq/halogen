---
title: Toggle
description: An on and off switch for a bool column, with icons and colors for each state and rules that require it on or off.
type: reference
related:
  - forms/checkbox
  - forms/toggle-buttons
  - forms/field-basics
  - tables/toggle-column
  - testing/forms
prerequisites:
  - forms
filament: Toggle
preview: A product's form with its name, slug, SKU, price and category, and the Featured toggle switched on under its helper text.
---

`Toggle` edits a boolean value with an on/off switch.

![A product's "Featured" switch, turned on, with "Shown on the store's home page" under it](/previews/forms/toggle.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .unique(),
            TextInput::new(Product::sku).label("SKU").required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .required(),
            Toggle::new(Product::featured).helper_text("Shown on the store's home page."),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The switch's label sits beside it. Create forms start with it off, and an omitted create value writes `false`. The server accepts only JSON `true` and `false`; `"true"`, `1` and `null` fail validation.

**Binds to:** `bool`. To represent the third state of `Option<bool>`, use [`Radio`](radio.md) or [`Select`](select.md) with boolean options.

**Compiles only on:** `bool` columns.

<details>
<summary>A toggle bound to a text column</summary>

```text
error[E0277]: a boolean component can't show a column of type `String`
   --> src/admin/resources/products.rs:6:21
    |
  6 |         Toggle::new(Product::name),
    |         ----------- ^^^^^^^^^^^^^ this column isn't `bool`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Boolean` is not implemented for `String`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`default`](#default), [`default_with`](#default_with) | `bool`, or `Fn(&User) -> bool` | Whether a create form starts with it on |
| [`on_icon`](#on_icon), [`off_icon`](#off_icon) | `Icon` | An icon in the switch for each state |
| [`on_color`](#on_color), [`off_color`](#off_color) | `Color` | The switch's color for each state |
| [`inline`](#inline) | `bool` | Puts the label beside the switch or above it |
| [`accepted`](#accepted) | | Requires the switch on |
| [`declined`](#declined) | | Requires the switch off |

`Toggle` also takes every [field option](field-basics.md).

## Values

### `default`

Sets the create form's switch state and supplies it when the create request omits the field. The implicit default is `false`.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Toggle};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Toggle::new(Product::featured).default(true)
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default)

### `default_with`

Computes the create default from the panel user. The closure returns `bool`:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Toggle};
# use crate::models::{Product, User};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// An admin's new product goes on the home page unless they say otherwise.
Toggle::new(Product::featured).default_with(|user: &User| user.is_admin())
#     ,))
# }
# fn main() {}
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default_with)

## Look

### `on_icon`

Places an icon inside the switch when its value is `true`.

[`on_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon)

### `off_icon`

Places an icon inside the switch when its value is `false`.

```rust,standalone_crate
# use app::*;
# use halogen::Icon;
# use halogen::form::{Form, Toggle};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Toggle::new(Product::featured)
    .on_icon(Icon::Star)
    .off_icon(Icon::StarOff)
#     ,))
# }
# fn main() {}
```

[`off_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_icon)

### `on_color`

Sets the active color, which defaults to `Color::Primary`.

[`on_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color)

### `off_color`

Sets the inactive color, which defaults to `Color::Gray`.

```rust,standalone_crate
# use app::*;
# use halogen::Color;
# use halogen::form::{Form, Toggle};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Toggle::new(Product::featured).on_color(Color::Success).off_color(Color::Danger)
#     ,))
# }
# fn main() {}
```

[`off_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_color)

### `inline`

Controls label placement. The default puts it beside the switch; `inline(false)` puts it above, aligned with other fields' labels.

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.inline)

## Rules

### `accepted`

Marks the switch required and requires its submitted value to be true on the server. Combining this with `declined` stops boot with "the `featured` toggle can't be both accepted and declined".

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted)

### `declined`

Requires the switch to be off. Only the server enforces this constraint.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined)

## Testing

Submit the state with `FormData` and reload the record. Shop permits only admins to edit products; [Test forms](../testing/forms.md) describes test setup.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_feature_a_product(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let featured = FormData::new().set(Product::featured, true);

    app.halogen()
        .update::<ProductResource>(&product.slug, featured)
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(Product::find_or_fail(product.id).await?.featured);
    Ok(())
}
```

## See also

- Reference: [`Checkbox`](checkbox.md), the same value as a checkbox
- Reference: [`ToggleColumn`](../tables/toggle-column.md), to switch it from the list
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
- [`Toggle` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html)
