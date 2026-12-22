---
title: Slider, ColorPicker and IconPicker
description: Choose a number, a range, a CSS color or an icon.
type: reference
related:
  - forms/text-input
  - forms/field-basics
  - forms/validation
---

Use a slider for a bounded quantity and a picker for a stored color or icon.

## Slider

::include[../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a Discount slider set to 10 on a track from 0 to 30."'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/1]{meta='title="admin/customers.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Bounds | `min_value`, `max_value` | `MinValue`, `MaxValue` | Replace the inclusive range of 0 to 100. |
| Increment | `step` | `Step` | Set the distance between positions from the minimum. |

Bind a number for one thumb or a two-element JSON array for two. The server rejects a reversed range or an endpoint outside the bounds.

<details>
<summary>Discount limits and ranges</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/4]{meta='preview="A Stock levels range slider with two thumbs at 10 and 60 on a track from 0 to 200."'}

::include[../../go/examples/shop/docs/forms/slider/admin/products.go#forms/slider/4]{meta='title="admin/products.go"'}

</details>

## ColorPicker [#color-picker]

`ColorPicker` writes CSS color text to a string column.

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-1]{meta='title="src/admin/resources/categories.rs" preview="The Headphones category shows #1d4ed8 beside a blue swatch in Color."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-1]{meta='title="admin/categories.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Notation | `format` | `Format` | Choose a representation in place of hexadecimal. |
| Opacity | `alpha` | `Alpha` | Allow an alpha channel. |
| Palette | `swatches` | `Swatches` | Show suggested colors. |

<details>
<summary>Formats, swatches and initial color</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-3]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-4]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-5]{meta='title="src/admin/resources/categories.rs" preview="Color starts with #1d4ed8 and a blue swatch on Create."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-5]{meta='title="admin/categories.go"'}

</details>

## IconPicker [#icon-picker]

`IconPicker` writes an icon's name to a string column. An [icon column](../tables/icon-column.md#icon-column) or an [icon entry](../infolists/icon-entry.md#icon-entry) without a mapping draws it.

::include[../../rust/examples/shop/docs/forms-fields/src/slider/icon_picker.rs#forms/slider/icon-picker-1]{meta='title="src/admin/resources/categories.rs" preview="The Headphones category shows a headphones icon beside its name in Icon."'}

::include[../../go/examples/shop/docs/forms/slider/icon-picker/admin/categories.go#forms/slider/icon-picker-1]{meta='title="admin/categories.go"'}

The user searches the panel's [icon sets](../panels/branding.md#icon-sets), then [Lucide](https://lucide.dev/icons/), by the words of an icon's name. The server rejects a name that neither draws.

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `only` | `Only` | Offer these icons in this order and reject any other. |

::include[../../rust/examples/shop/docs/forms-fields/src/slider/icon_picker.rs#forms/slider/icon-picker-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/slider/icon-picker/admin/categories.go#forms/slider/icon-picker-2]{meta='title="admin/categories.go"'}
