# Color Picker

Let your team pick a color or type its code.

## Introduction

A color picker lets your team choose a color, and saves its code in a text column:

```rs title="src/admin/resources/categories.rs" preview="An open Color picker with blue chosen and the input holding #1d4ed8."
use halogen::form::{ColorPicker, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([ColorPicker::new(Category::color)])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
}
```

The square in the input opens the picker. If someone already knows the code, they may type it instead.

By default, the column holds a hexadecimal code such as `#1d4ed8`. The server refuses text that isn't a color in that format. If the column is nullable, the input also has a button to clear the color.

Like every field, a color picker has methods for its [label, help and required mark](fields.md).

## Changing the format

You may save the color in another notation using the `format` method. In this example, the store's theme expects OKLCH:

```rs title="src/admin/resources/categories.rs" preview="A Color input holding oklch(0.488 0.243 264.376)."
ColorPicker::new(Category::color).format(ColorFormat::Oklch),
```

You may choose from these formats:

| Format | In code | Example |
|---|---|---|
| Hexadecimal | `ColorFormat::Hex` | `#f59e0b` |
| RGB | `ColorFormat::Rgb` | `rgb(245 158 11)` |
| HSL | `ColorFormat::Hsl` | `hsl(37.69 92.13% 50.2%)` |
| OKLCH | `ColorFormat::Oklch` | `oklch(0.7686 0.1647 70.08)` |

A picker takes one format and refuses the others.

## Choosing transparency

If the color may be see-through, you may add a slider for its transparency using `alpha`:

```rs title="src/admin/resources/categories.rs" preview="An open Color picker with a second slider for transparency, holding #1d4ed880."
ColorPicker::new(Category::color).alpha(),
```

The transparency becomes part of the code, as in `#1d4ed880` or `rgb(29 78 216 / 0.5)`. Without this method, the picker only offers solid colors, but the server still accepts a transparent one.

## Suggesting colors

If your store has its own colors, you may show them in the picker using `swatches`:

```rs title="src/admin/resources/categories.rs" preview="An open Color picker with blue, green and orange swatches at the bottom."
ColorPicker::new(Category::color).swatches(["#1d4ed8", "#16a34a", "#ea580c"]),
```

Your team chooses one of them with a click. They may still pick any other color.

## Setting a default value

You may start the create page with a color using the `default` method:

```rs title="src/admin/resources/categories.rs" preview="A Color input filled with #1d4ed8 on the create page."
ColorPicker::new(Category::color).default("#1d4ed8"),
```

If the color depends on who opens the form, pass a function to `default_with`. A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A color picker also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Color | `ColorPicker::new` | Pick a color and save its code. |
| Notation | `format` | Save RGB, HSL or OKLCH instead of hexadecimal. |
| Transparency | `alpha` | Show a slider for transparency. |
| Palette | `swatches` | Suggest colors in the picker. |
| Initial value | `default`, `default_with` | Prefill the create page. |
