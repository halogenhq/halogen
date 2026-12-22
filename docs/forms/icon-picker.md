---
title: Icon Picker
description: Let your team search for an icon and save its name.
type: reference
related:
  - forms/fields
  - forms/color-picker
  - infolists/icon-entry
  - tables/icon-column
  - panels/appearance
api:
  rust: halogen::form::IconPicker
  go: halogenhq.dev/halogen/form.IconPicker
---

## Introduction

An icon picker lets your team choose an icon by looking at it. For example, each category of the shop may have an icon in the store's menu:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/icon_picker.rs#forms/icon-picker/1]{meta='title="src/admin/resources/categories.rs" preview="An open Icon picker with a search box above a grid of icons, where the headphones are chosen."'}

::include[../../go/examples/shop/docs/forms/slider/icon-picker/admin/categories.go#forms/icon-picker/1]{meta='title="admin/categories.go"'}

The picker offers every [Lucide](https://lucide.dev/icons/) icon. If you've added [icon sets](../panels/appearance.md#icon-sets) to the panel, theirs come first. Your team may search by the words of an icon's name, such as "shopping bag".

Halogen saves the name in a text column, such as `headphones`. The name of an icon from a set starts with `custom:`, as in `custom:shop-icons-mark`. When the form is submitted, the server rejects a name that has no drawing.

If the column is nullable and the field isn't required, the input also has a button to clear the icon.

Like every field, an icon picker has methods for its [label, help and required mark](fields.md).

## Showing the chosen icon

To draw the icon in a list, pass the same field to an [icon column](../tables/icon-column.md#showing-a-stored-icon). It finds the icon from the stored name:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/stored]{meta='title="src/admin/resources/categories.rs" preview="Headphones, a speaker and a watch, each beside the name of its category."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/categories.go#tables/icon-column/stored]{meta='title="admin/categories.go"'}

On the View page, an [icon entry](../infolists/icon-entry.md#showing-a-stored-icon) does the same.

## Limiting the icons

Your store may only have room for a few icons that look good together. Pass them to the :rust[`only`]:go[`Only`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/icon_picker.rs#forms/icon-picker/only]{meta='title="src/admin/resources/categories.rs" preview="An open Icon picker offering headphones, a speaker, a watch and a camera."'}

::include[../../go/examples/shop/docs/forms/slider/icon-picker/admin/categories.go#forms/icon-picker/only]{meta='title="admin/categories.go"'}

The picker shows them in this order, and the server rejects any other icon.

You may also list an icon that your own [frontend code registers](../panels/appearance.md#icon-sets). The server doesn't know these icons, so the picker only offers them when you name them here.

## Setting a default value

You may start the create page with an icon using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/icon_picker.rs#forms/icon-picker/default]{meta='title="src/admin/resources/categories.rs" preview="An Icon input holding a package on the create page."'}

::include[../../go/examples/shop/docs/forms/slider/icon-picker/admin/categories.go#forms/icon-picker/default]{meta='title="admin/categories.go"'}

If you limit the icons, the default must be one of them, or the panel fails to start.

If the icon depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]. You may read about [defaults](fields.md#setting-a-default) on the fields page.

## Available methods

An icon picker also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Icon | `IconPicker::new` | `NewIconPicker` | Pick an icon and save its name. |
| Choices | `only` | `Only` | Offer these icons in this order and reject any other. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |
