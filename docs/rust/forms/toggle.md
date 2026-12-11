---
title: Toggle
description: Toggle writes a boolean through an on/off switch.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Toggle
---

`Toggle` writes a boolean through an on/off switch.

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

**Binds to:** `bool`.

**Compiles only on:** `Boolean` columns. Create starts off and writes `false` when omitted unless a default overrides it. Nullable third states belong in a select or radio group.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `bool` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Active icon](#on_icon) | `on_icon` | `Icon` | Draw the supplied `Icon` inside the switch when its value is `true`. |
| [Inactive icon](#off_icon) | `off_icon` | `Icon` | Draw the supplied `Icon` inside the switch when its value is `false`. |
| [Active color](#on_color) | `on_color` | `Color` | Color the active switch with a semantic `Color`; the default is `Color::Primary`. |
| [Inactive color](#off_color) | `off_color` | `Color` | Color the inactive switch with a semantic `Color`; the default is `Color::Gray`. |
| [Label above the switch](#without_inline) | `without_inline` | — | Move the label above the switch. |
| [Required agreement](#accepted) | `accepted` | — | Require the boolean value `true` and mark the control required. |
| [Required refusal](#declined) | `declined` | — | Require the boolean value `false` on the server. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

These options change the control’s presentation. They do not change the value stored by the model.

### Active icon [#on_icon]

Draw the supplied `Icon` inside the switch when its value is `true`.

[`on_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon)

### Inactive icon [#off_icon]

Draw the supplied `Icon` inside the switch when its value is `false`.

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

### Active color [#on_color]

Color the active switch with a semantic `Color`; the default is `Color::Primary`.

[`on_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color)

### Inactive color [#off_color]

Color the inactive switch with a semantic `Color`; the default is `Color::Gray`.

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

### Label above the switch [#without_inline]

Move the label above the switch. The default places it beside the switch.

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

Rules apply during a write, including a direct submission that bypasses the control.

### Required agreement [#accepted]

Require the boolean value `true` and mark the control required. Combining this with `declined` stops boot.

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted)

### Required refusal [#declined]

Require the boolean value `false` on the server. Combining this with `accepted` stops boot.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
