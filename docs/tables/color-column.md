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

A color column shows a swatch beside a CSS color such as `#2563eb`. Pass a field that holds one color or a list to :rust[`ColorColumn::new`]:go[`table.NewColorColumn`]:php[`ColorColumn::make`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/color_column.rs#tables/color-column/swatches]{meta='preview="Two products with a Colors column: two swatches for the headphones and one for the earbuds, each beside its hex code."'}

::include[../../go/examples/shop/docs/tables/icon-column/color-column/admin/resource.go#tables/color-column/swatches]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/ColorColumn/ProductResource.php#tables/color-column/swatches]{meta='title="app/Admin/ProductResource.php"'}

The code beside the swatch helps your team tell similar shades apart. If the field holds a single color, you may also let them [search](searching.md) for its code :rust[using `searchable`]:go[using `Searchable`]:php[using `searchable`].

## Copying several colors

If your team needs the colors for a product page, you may add a copy button using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]. It copies every color in the cell, separated by a comma and a space.

By default, swatches stay on one line. If the field holds a list, you may let it continue on another line using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/color_column.rs#tables/icon-column/color-column-1]{meta='preview="A Comes in column with three swatches and their codes in the first row, one in the second and a copy button on each row."'}

::include[../../go/examples/shop/docs/tables/icon-column/color-column/admin/products.go#tables/icon-column/color-column-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/color-column.php#tables/icon-column/color-column-1]{meta='title="app/Admin/ProductResource.php"'}

## Available methods

A color column also has the [methods that columns share](columns.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Colors | `ColorColumn::new` | `NewColorColumn` | `ColorColumn::make` | Show a swatch and the text of each color. |
| Clipboard | `copyable` | `Copyable` | `copyable` | Copy all the color values in the cell. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let swatches take more than one line. |
