---
title: Color Entry
description: Show a swatch beside each color and let your team copy the values.
type: reference
related:
  - infolists/entries
  - infolists/image-entry
  - tables/color-column
  - forms/color-picker
filament: ColorEntry
api:
  rust: halogen::entries::ColorEntry
  go: halogenhq.dev/halogen/entries.ColorEntry
---

## Introduction

A color entry shows a swatch beside a CSS color such as `#1d4ed8`. For example, the shop shows the colors a product comes in. Pass a field that holds one color or a list to :rust[`ColorEntry::new`]:go[`entries.NewColorEntry`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/color_entry.rs#infolists/icon-entry/color-entry-1]{meta='title="src/admin/resources/products.rs" preview="Three swatches, each beside its hex code."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/color_entry.go#infolists/icon-entry/color-entry-1]{meta='title="admin/products.go"'}

The code beside the swatch helps your team tell similar shades apart.

:::rust
The compiler rejects a column that holds something else, such as a stock count:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/color_entry_usage_2.rs#infolists/icon-entry/color-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```
:::

## Copying the colors

You may add a copy button using :rust[`copyable`]:go[`Copyable`]. It copies every color, separated by a comma and a space. By default, the swatches stay on one line, so this example also lets them continue on another using :rust[`wrap`]:go[`Wrap`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/color_entry.rs#infolists/color-entry/copyable]{meta='title="src/admin/resources/products.rs" preview="Three swatches and their codes beside a copy button."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/color_entry.go#infolists/color-entry/copyable]{meta='title="admin/products.go"'}

Only a list can wrap. :rust[The compiler rejects `wrap` on a single color.]:go[The panel fails to start if you use `Wrap` on a single color.]

## Available methods

A color entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Colors | `ColorEntry::new` | `NewColorEntry` | Show a swatch and the text of each color. |
| Copy | `copyable` | `Copyable` | Copy all the colors. |
| Wrapping | `wrap` | `Wrap` | Let the swatches take more than one line. |
