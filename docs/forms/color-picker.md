---
title: ColorPicker
description: A field that edits a color stored as CSS text, in hex or another notation, with a picker, an optional transparency slider and swatches.
type: reference
related:
  - tables/color-column
  - infolists/color-entry
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: ColorPicker
---

`ColorPicker` combines a CSS color input with a swatch that opens a visual picker.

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

Opening the swatch reveals a color area, hue slider and the supplied palette. Typing in the input selects the same value. An empty input shows a crossed swatch; nullable fields offer a button to clear their color.

**Binds to:** `String` and `Option<String>`.

**Compiles only on:** text columns.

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

| Method | Takes | Does |
|---|---|---|
| [`format`](#format) | `ColorFormat` | Writes the color in another CSS notation |
| [`alpha`](#alpha) | | Adds a slider for transparency |
| [`swatches`](#swatches) | colors as CSS text | Offers a palette, one click each |
| [`default`](#default), [`default_using`](#default_using) | a color, or `Fn(&User) -> color` | The color a create form starts with |

Use shared [field options](field-basics.md) for labels, helper text and access restrictions.

## Color

The stored notation determines both the picker channels and server validation:

| `ColorFormat` | Writes |
|---|---|
| `Hex` | `#f59e0b`, or with transparency `#f59e0b80`; the default |
| `Rgb` | `rgb(245 158 11)`, or with transparency `rgb(245 158 11 / 0.5)` |
| `Hsl` | `hsl(37.69 92.13% 50.2%)` |
| `Oklch` | `oklch(0.7686 0.1647 70.08)` |

### `format`

`ColorPicker::format` chooses the notation, with `ColorFormat::Hex` as the default. A hex field rejects malformed text with "The color field must be a valid hexadecimal color."

For a category accent stored as OKLCH, use this chain in the resource's `form`:

```rust,standalone_crate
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

An OKLCH field rejects hex text and named colors with "The color field must be a valid color."

### `alpha`

`ColorPicker::alpha` reveals a transparency slider. The resulting CSS text includes alpha, for example `#1d4ed880` or `rgb(29 78 216 / 0.5)`.

[`alpha` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.alpha)

### `swatches`

`ColorPicker::swatches` places selectable colors below the picker controls. Supply each color in the field's chosen notation:

```rust,standalone_crate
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

### `default`

`ColorPicker::default` supplies the initial Create color, including when a create request leaves the field out:

```rust,standalone_crate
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

### `default_using`

`ColorPicker::default_using` computes that initial color for the panel user. The closure takes `&User` and returns color text.

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default_using)

## Testing

Check that a write rejects invalid color text and accepts a hex value. Shop requires an admin to edit categories; [Test forms](../testing/forms.md) explains how to act as that user.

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

- Reference: [`ColorColumn`](../tables/color-column.md), which shows the color in a list
- Reference: [`ColorEntry`](../infolists/color-entry.md), on a View page
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
- [`ColorPicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html)
