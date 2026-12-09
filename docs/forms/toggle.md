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

`Toggle` is a switch that turns a `bool` column on or off.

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

The switch starts off, so a create whose input leaves it out writes `false`, and its label sits beside it. It writes `true` or `false` and nothing else: the server refuses `"true"`, `1` or `null` with the field's error.

**Binds to:** a `bool` column. A nullable `Option<bool>` has three states, which a [`Radio`](radio.md) or a [`Select`](select.md) with `boolean()` shows.

**Compiles only on a `bool` column:**

<details>
<summary><code>Toggle::new</code> on a text column</summary>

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

`Toggle` also takes every [field option](field-basics.md), such as `label`, `helper_text`, `hidden_on` and `disabled`.

## Values

### `default`

Whether the switch starts on in a create form, which a create also writes when its input leaves the field out. Without it, the switch starts off.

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

Works the starting state out when the create page opens, from the user who opens it. The closure takes the panel's user type and returns a `bool`.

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

Shows an icon in the switch while it is on.

[`on_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon)

### `off_icon`

Shows an icon in the switch while it is off.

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

Colors the switch while it is on: `Color::Primary` unless set.

[`on_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color)

### `off_color`

Colors the switch while it is off: `Color::Gray` unless set.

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

Whether the label sits beside the switch, as it does unless set, or above it with `inline(false)`, where the form's other fields keep their labels. Use `inline(false)` in a grid of fields whose labels line up.

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.inline)

## Rules

### `accepted`

Requires the switch on, in the browser and through the `accepted` rule on the server, as for agreeing to terms. A toggle can't be both accepted and declined: the panel fails to boot with "the `featured` toggle can't be both accepted and declined".

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted)

### `declined`

Requires the switch off, through the `declined` rule. The browser has no constraint for it, so only the server checks.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined)

## Testing

Send the switch's state with `FormData` and read the record back. In Shop, only an admin changes the catalog. [Test forms](../testing/forms.md) covers the helpers.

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
