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
preview: A category's form with its name, its slug and a Color field showing its hex value beside a swatch.
---

`ColorPicker` is a field that edits a color, which a text column stores as CSS.

![A category's "Color" field showing #1d4ed8 beside a blue swatch, its picker open with a color area, a hue slider and seven swatches](/previews/forms/color-picker.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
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

The input holds the color's text, such as `#1d4ed8`, beside a swatch that opens the picker: a color area, a hue slider and the field's swatches. The user types the text or picks the color. An empty input shows the swatch crossed out, and on a nullable column a button beside the input clears the color.

The column stores hex unless [`format`](#format) chooses another notation, and the server requires a color in that notation: "The color field must be a valid hexadecimal color."

**Binds to:** a `String` or `Option<String>` column.

**Compiles only on a text column:**

<details>
<summary><code>ColorPicker::new</code> on a <code>bool</code> column</summary>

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
| [`default`](#default), [`default_with`](#default_with) | a color, or `Fn(&User) -> color` | The color a create form starts with |

`ColorPicker` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Color

### `format`

Writes the color in another notation than hex, and the picker edits that space's channels. The server then requires a color in that notation, so an `oklch` field refuses `#1d4ed8` and `orange` alike, with "The color field must be a valid color."

| `ColorFormat` | Writes |
|---|---|
| `Hex` | `#f59e0b`, or with transparency `#f59e0b80`; the default |
| `Rgb` | `rgb(245 158 11)`, or with transparency `rgb(245 158 11 / 0.5)` |
| `Hsl` | `hsl(37.69 92.13% 50.2%)` |
| `Oklch` | `oklch(0.7686 0.1647 70.08)` |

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

### `alpha`

Adds a slider that makes the color transparent, which the color's text then carries, as `#1d4ed880` or `rgb(29 78 216 / 0.5)`.

[`alpha` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.alpha)

### `swatches`

Offers these colors under the picker, each one click away, such as the brand's palette. Each is CSS text in the field's notation.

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

The color a create page starts with, which a create also writes when its input leaves the field out.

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

### `default_with`

Works the starting color out when the create page opens, from the user who opens it. The closure takes the panel's user type and returns the color's text.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default_with)

## Testing

Send a color with `FormData` and assert the field's error for text that isn't one. In Shop, only an admin changes the catalog. [Test forms](../testing/forms.md) covers the helpers.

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
