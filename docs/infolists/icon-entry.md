---
title: Icon, image, color, progress, sparkline, code and key-value entries
description: Present a status, photo gallery, palette, target, trend, source listing or specification table on a record.
type: reference
related:
  - infolists/entry-basics
  - infolists/text-entry
  - infolists/repeatable-entry
  - panels/branding
prerequisites:
  - infolists
---

These entries share the options in [Entry basics](entry-basics.md).

## IconEntry [#icon-entry]

`IconEntry` pairs a symbol with its meaning.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/1]{meta='title="src/admin/resources/products.rs" preview="Green checks accompany Active and On the home page."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Boolean | `boolean` | `Boolean` | Shows a check for **Yes** and a cross for **No**. |
| Symbols | `true_icon`, `false_icon` | `TrueIcon`, `FalseIcon` | Enables boolean display and replaces either symbol. |
| Tones | `true_color`, `false_color` | `TrueColor`, `FalseColor` | Enables boolean display and replaces success or gray. |
| Values | `icons`, `colors`, `labels` | `Icons`, `Colors`, `Labels` | Maps each value to a symbol, color and accessible name. |
| Compact | `icon_only` | `IconOnly` | Shows the name on hover and focus. |
| Size | `size` | `Size` | Changes the default large icon. |
| Wrapping | `wrap` | `Wrap` | Allows a list to span lines. |

A text value without a mapping names its own icon, as an [icon picker](../forms/slider.md#icon-picker) stores it.

### Distinguish flags from statuses

Use boolean options on flags.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/4]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green check and the label Yes for the headphones."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green star and the label Yes for the headphones."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/6]{meta='title="src/admin/resources/products.rs" preview="Featured shows a blue check beside Yes."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Home shows a green check with Yes, and Office shows a gray cross with No."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/7]{meta='title="admin/customers.go"'}

Map each status to a built-in icon or a registered [custom icon](../panels/branding.md#icon-sets).

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Status entry with a truck icon in the primary colour and the label Shipped for the first order."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/orders.go#infolists/icon-entry/8]{meta='title="admin/orders.go"'}

:::rust
<details>
<summary>Why a status can’t take a boolean icon</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/usage_2.rs#infolists/icon-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
```

</details>
:::

### Fit icons into a narrow space

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/9]{meta='title="src/admin/resources/products.rs" preview="Featured shows a green check without adjacent Yes text."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/9]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/10]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a medium-sized green check and the label Yes for the headphones."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/10]{meta='title="admin/products.go"'}

Wrapping controls layout. This example leaves the channels unmapped, so they appear as placeholders.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/11]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/11]{meta='title="admin/customers.go"'}

## ImageEntry [#image-entry]

`ImageEntry` displays photos from URLs or stored paths.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Alternative | `alt`, `decorative` | `Alt`, `Decorative` | Describes each image or marks it as redundant. One is required. |
| Storage | `disk` | `Disk` | Resolves paths on the named disk. |
| Access | `visibility` | `Visibility` | Chooses public URLs or signed URLs valid for 30 minutes. |
| Missing files | `check_file_existence` | `CheckFileExistence` | Skips missing files at one lookup per path. |
| Fallback | `default_url` | `DefaultURL` | Supplies an image when none remains. |
| Dimensions | `size`, `image_width` | `Size`, `ImageWidth` | Sets height and width in CSS pixels. Height defaults to 128. |
| Crop | `circular`, `square` | `Circular`, `Square` | Crops to a circle or square. |
| Stack | `stacked`, `overlap` | `Stacked`, `Overlap` | Overlaps photos by 8 pixels unless specified. |
| Outline | `ring` | `Ring` | Sets ring thickness from 0 to 8 pixels, default 2. |
| Count | `limit` | `Limit` | Shows the first photos and counts the rest. |
| Wrapping | `wrap` | `Wrap` | Allows another line of photos. |

### Choose alternative text

Mark a photo decorative only when nearby text conveys its meaning.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-4]{meta='title="admin/products.go"'}

:::rust
<details>
<summary>Why a photo needs alternative text or a decorative mark</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/image_entry_usage_2.rs#infolists/icon-entry/image-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: `halogen::entries::ImageEntry<app::models::Product, Option<laravel::db::json::Json<Vec<String>>>>` isn't a component of an `Infolist<app::models::Product>`
```

</details>
:::

### Resolve stored paths

Match the [upload disk](../forms/file-upload.md). The `public` disk defaults to public URLs. Others sign them. Visibility alone selects the default disk. File checks require either setting.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-8]{meta='title="admin/products.go"'}

## ColorEntry [#color-entry]

`ColorEntry` shows a swatch beside each CSS color string.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/color_entry.rs#infolists/icon-entry/color-entry-1]{meta='title="src/admin/resources/products.rs" preview="A product’s colors as three swatches."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/color_entry.go#infolists/icon-entry/color-entry-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Clipboard | `copyable` | `Copyable` | Copies the color text. |
| Wrapping | `wrap` | `Wrap` | Lets a list span lines. |

:::rust
<details>
<summary>Why a stock count can’t supply a color</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/color_entry_usage_2.rs#infolists/icon-entry/color-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```

</details>
:::

## ProgressEntry [#progress-entry]

`ProgressEntry` shows a number against a required maximum, with both values beside the bar.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-1]{meta='title="src/admin/resources/products.rs" preview="A product’s name beside its Stock entry, a quarter-full bar with the text 25 of 100."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Maximum | `max_value`, `max`, `max_with` | `MaxValue`, `Max`, `MaxFunc` | Uses a positive constant, numeric column or calculation. |
| Color | `color` | `Color` | Sets the color below the first threshold. |
| Thresholds | `thresholds` | `Thresholds` | Uses the highest percentage reached. |
| Quota | `lower_is_better` | `LowerIsBetter` | Warns from 75% and signals danger at 100%. |
| Count | `count` | `NewCountProgressEntry` | Counts related records. |
| Sum | `sum` | `NewSumProgressEntry` | Totals a related numeric column. |

### Choose a maximum

If the maximum is withheld, missing or nonpositive, only the number appears. Everyone who sees the bar can read a computed maximum.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-3]

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-4]

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-4]{meta='title="admin/products.go"'}

:::rust
<details>
<summary>Why a status can’t fill a bar</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/progress_entry_usage_2.rs#infolists/icon-entry/progress-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```

</details>
:::

### Highlight low stock

The default bar changes from primary to success when full. Use thresholds for low stock.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-5]{meta='preview="A Stock entry with an amber bar, a quarter full, and the text 25 of 100."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-5]{meta='title="admin/products.go"'}

### Measure customer activity

:::go
Tag the customer’s result fields `model:"count"` and `model:"sum=orders.total"`.
:::

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-6]

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-6]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-7]

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-7]{meta='title="admin/customers.go"'}

## SparklineEntry [#sparkline-entry]

`SparklineEntry` draws how a record’s related records come in as a line without axes.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/icon-entry/sparkline-entry-1]{meta='title="src/admin/resources/customers.rs" preview="An Orders per month entry with a line of several peaks."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/sparkline_entry.go#infolists/icon-entry/sparkline-entry-1]{meta='title="admin/customers.go"'}

It takes the options of [SparklineColumn](../tables/icon-column.md#sparkline-column) and names its result the same way. The related resource’s policy and scope apply: a user who can’t list its records sees the placeholder.

## CodeEntry [#code-entry]

`CodeEntry` preserves source text and indents structured JSON values.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/code_entry.rs#infolists/icon-entry/code-entry-1]{meta='title="src/admin/resources/products.rs" preview="A product’s structured data as highlighted JSON-LD with a copy button."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/code_entry.go#infolists/icon-entry/code-entry-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Syntax | `language` | `Language` | Highlights the chosen language. Plain text is the default. |
| Clipboard | `copyable` | `Copyable` | Copies the code. |

## KeyValueEntry [#key-value-entry]

`KeyValueEntry` shows a JSON string map or ordered string pairs in two columns.

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/key_value_entry.rs#infolists/icon-entry/key-value-entry-1]{meta='title="src/admin/resources/products.rs" preview="A product’s specifications as a table of keys and values for its weight, battery and Bluetooth version."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/key_value_entry.go#infolists/icon-entry/key-value-entry-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Headings | `key_label`, `value_label` | `KeyLabel`, `ValueLabel` | Replaces **Key** and **Value**. |

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/key_value_entry.rs#infolists/icon-entry/key-value-entry-4]{meta='title="src/admin/resources/products.rs" preview="A Specifications table with Specification and Detail headings, listing the headphones’ battery of 40 hours, Bluetooth 5.3 and weight of 250 g."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/key_value_entry.go#infolists/icon-entry/key-value-entry-4]{meta='title="admin/products.go"'}

:::rust
<details>
<summary>Why a description can’t supply pairs</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/key_value_entry_usage_2.rs#infolists/icon-entry/key-value-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```

</details>
:::
