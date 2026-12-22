---
title: Color Column
description: Show a swatch beside each color and let your team copy the values.
type: reference
related:
  - tables/columns
  - tables/image-column
  - tables/text-column
filament: ColorColumn
api:
  rust: halogen::table::ColorColumn
  go: halogenhq.dev/halogen/table.ColorColumn
---

## Introduction

A color column shows a swatch beside a CSS color such as `#2563eb`. You may pass a field that holds one color or a list to :rust[`ColorColumn::new`]:go[`table.NewColorColumn`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/color_column.rs#tables/color-column/swatches]{meta='preview="A Colors column with three swatches in the first row and one in the second, each beside its hex code."'}

::include[../../go/examples/shop/docs/tables/icon-column/color-column/admin/products.go#tables/color-column/swatches]{meta='title="admin/products.go"'}

The text helps your team tell similar shades apart. You may change the heading using the :rust[`label`]:go[`Label`] method, as you can on [other columns](columns.md).

## Copying several colors

If your team needs the colors for a product page, you may add a copy button using :rust[`copyable`]:go[`Copyable`]. It copies every color in the cell, separated by a comma and a space.

By default, swatches stay on one line. Use :rust[`wrap`]:go[`Wrap`] to let a long list continue on another line:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/color_column.rs#tables/icon-column/color-column-1]{meta='preview="A Comes in column with three swatches and their codes in the first row, one in the second and a copy button on each row."'}

::include[../../go/examples/shop/docs/tables/icon-column/color-column/admin/products.go#tables/icon-column/color-column-1]{meta='title="admin/products.go"'}

## Available methods

A color column also has the [methods that columns share](columns.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Colors | `ColorColumn::new` | `NewColorColumn` | Show a swatch and the text of each color. |
| Clipboard | `copyable` | `Copyable` | Copy all the color values in the cell. |
| Wrapping | `wrap` | `Wrap` | Let swatches take more than one line. |
