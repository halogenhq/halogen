---
title: Toggle
description: Edit a boolean through an on and off switch, with state icons, colors, defaults and validation rules.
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
---

`Toggle` edits a boolean with a switch that shows whether its value is on or off.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form with its name, slug, SKU, price and category, and the Featured toggle switched on under its helper text."}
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

The label appears beside the switch. Create starts with the switch off unless a default overrides it, and an omitted create value writes `false`. Server validation accepts JSON `true` and `false` only; `"true"`, `1` and `null` are invalid.

**Binds to:** `bool`. For a nullable boolean's third state, use [`Radio`](radio.md) or [`Select`](select.md) with boolean choices.

**Compiles only on:** columns of type `bool`.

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
| [`default`](#default), [`default_using`](#default_using) | `bool`, or `Fn(&User) -> bool` | Whether a create form starts with it on |
| [`on_icon`](#on_icon), [`off_icon`](#off_icon) | `Icon` | An icon in the switch for each state |
| [`on_color`](#on_color), [`off_color`](#off_color) | `Color` | The switch's color for each state |
| [`without_inline`](#without_inline) | | Puts the label above the switch |
| [`accepted`](#accepted) | | Requires the switch on |
| [`declined`](#declined) | | Requires the switch off |

Use the shared [field options](field-basics.md) for labels, helper text and field access.

## Values



### `default`

`Toggle::default` sets the Create switch state and supplies a value when the create request omits the field. Without an explicit default, the value is `false`.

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

### `default_using`

`Toggle::default_using` calculates the Create state from the panel user. Its closure returns `bool`:

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Toggle};
# use crate::models::{Product, User};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// An admin's new product goes on the home page unless they say otherwise.
Toggle::new(Product::featured).default_using(|user: &User| user.is_admin())
#     ,))
# }
# fn main() {}
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default_using)

## Look



### `on_icon`

`Toggle::on_icon` displays an icon inside the switch for a `true` value.

[`on_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon)

### `off_icon`

`Toggle::off_icon` displays an icon inside the switch for a `false` value.

```rust,standalone_crate {preview="A Featured toggle switched on with a star icon in its thumb, for the Aria Wireless Headphones."}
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

`Toggle::on_color` changes the active color from its default `Color::Primary`.

[`on_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color)

### `off_color`

`Toggle::off_color` changes the inactive color from its default `Color::Gray`.

```rust,standalone_crate {preview="A Featured toggle switched on in green, for the Aria Wireless Headphones."}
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

### `without_inline`

A toggle's label sits beside its switch. `without_inline` puts it above the switch, where other fields' labels sit:

```rust,standalone_crate {preview="A Featured label above a switch that is on."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::featured).without_inline(),))
}
# fn main() {}
```

[`without_inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.without_inline)

## Rules



### `accepted`

`Toggle::accepted` marks the switch required and makes server validation require `true`. Combining it with `declined` prevents boot with "the `featured` toggle can't be both accepted and declined".

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted)

### `declined`

`Toggle::declined` requires `false` in server validation. The browser does not enforce this rule.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined)

## Testing

Send the boolean through `FormData`, then reload the record and assert its state. Shop restricts product edits to admins; the [form testing guide](../testing/forms.md) covers setup.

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
