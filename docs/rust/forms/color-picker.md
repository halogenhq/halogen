---
title: ColorPicker
description: ColorPicker edits a CSS color through a text input and visual picker.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ColorPicker
---

`ColorPicker` edits a CSS color through a text input and visual picker.

## Usage

```rust,standalone_crate {title="src/admin/resources/categories.rs" preview="A category's form with its name, its slug and a Color field showing its hex value beside a swatch."}
# use app::*;
use halogen::form::{ColorPicker, Derive, Form, TextInput};
use halogen::table::{ColorColumn, Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

/// The palette of the store's theme, which every shelf's accent comes from.
const PALETTE: [&str; 6] =
    ["#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#ea580c", "#db2777"];

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .unique(),
            ColorPicker::new(Category::color)
                .swatches(PALETTE)
                .helper_text("The shelf's accent on the store."),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).searchable(),
            ColorColumn::new(Category::color).label("Accent"),
        ))
    }
}
# fn main() {}
```

**Binds to:** `String` and `Option<String>`.

**Compiles only on:** `Text` columns. The swatch opens a color area and hue control. Nullable fields can clear their value; empty fields show a crossed swatch.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a text field can't edit a column of type `bool`
   --> src/admin/resources/products.rs:6:26
    |
  6 |         ColorPicker::new(Product::featured),
    |         ---------------- ^^^^^^^^^^^^^^^^^ this column isn't text
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Text` is not implemented for `bool`
    = note: text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Color notation](#format) | `format` | `ColorFormat` | Choose `ColorFormat::Hex`, `Rgb`, `Hsl` or `Oklch`. |
| [Transparency](#alpha) | `alpha` |  | Expose an alpha slider and include transparency in the stored CSS color. |
| [Color palette](#swatches) | `swatches` | colors as CSS text | Offer selectable CSS colors below the picker. |
| [Initial value](#default) | `default` | `impl Into<String>` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Color

The selected notation determines both the picker’s channels and the accepted stored text. Examples include `#1d4ed8`, `rgb(29 78 216)`, `hsl(224 76% 48%)` and `oklch(0.546 0.245 262.88)`. Invalid hex text reports “The color field must be a valid hexadecimal color.”

### Color notation [#format]

Choose `ColorFormat::Hex`, `Rgb`, `Hsl` or `Oklch`. The server validates the selected notation; Hex is the default.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{ColorFormat, ColorPicker, Form};
# use crate::models::Category;
# fn form(form: Form<Category>) -> Form<Category> {
#     form.components((
// The store's theme mixes its accents in OKLCH.
ColorPicker::new(Category::color).format(ColorFormat::Oklch)
#     ,))
# }
# fn main() {}
```

[`format` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.format)

### Transparency [#alpha]

Expose an alpha slider and include transparency in the stored CSS color.

[`alpha` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.alpha)

### Color palette [#swatches]

Offer selectable CSS colors below the picker. Supply colors in the configured notation.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{ColorPicker, Form};
# use crate::models::Category;
# fn form(form: Form<Category>) -> Form<Category> {
#     form.components((
ColorPicker::new(Category::color).swatches(["#1d4ed8", "#16a34a", "#ea580c"])
#     ,))
# }
# fn main() {}
```

[`swatches` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.swatches)

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{ColorPicker, Form};
# use crate::models::Category;
# fn form(form: Form<Category>) -> Form<Category> {
#     form.components((
ColorPicker::new(Category::color).default("#1d4ed8")
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default_with)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

```rust,no_run,test_harness {title="tests/categories.rs"}
use app::admin::resources::CategoryResource;
use app::models::{Category, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_shelfs_accent_is_a_hex_color(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let audio = Category::factory().create().await?;
    let edit = app.halogen().edit_url::<CategoryResource>(audio.id);
    let save = |color: &str| {
        let input = FormData::new().set(Category::color, color);
        app.halogen()
            .update::<CategoryResource>(audio.id, input)
            .acting_as(&admin)
            .submitted_from(&edit)
    };

    save("orange").await.assert_redirect_back_with_errors(&["color"]);
    save("#ea580c").await.assert_redirect_back_without_errors();
    let audio = Category::find_or_fail(audio.id).await?;
    assert_eq!(audio.color.as_deref(), Some("#ea580c"));
    Ok(())
}
```

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
