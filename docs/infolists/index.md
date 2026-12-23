---
title: Introduction
description: Choose what your team reads on a record's View page, in a confirmation or beside the fields of a form.
type: explanation
related:
  - infolists/entries
  - infolists/text-entry
  - resources/viewing-records
  - forms/sections
filament: Infolist
api:
  rust: halogen::entries::Infolist
  go: halogenhq.dev/halogen/entries.Infolist
---

## Introduction

An infolist shows one record for reading. Each value has a label, and nothing on the page can be edited. Each of these values is called an entry.

By default, a resource's [View page](../resources/viewing-records.md) shows the form with its fields locked. You may give the page an infolist when reading calls for other values or another layout.

For example, someone checks a product before the shop publishes it. They need the photos, the status, the category, the price and the stock on one page:

::include[../../rust/examples/shop/docs/infolists/src/index.rs#infolists/index/2]{meta='title="src/admin/resources/products.rs" preview="Two overlapping photos of headphones above a green Active badge, the category Headphones, a price of $249.00 and 25 units in stock."'}

::include[../../go/examples/shop/docs/infolists/index/admin/products.go#infolists/index/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Infolists/Published/ProductResource.php#infolists/index/2]{meta='title="app/Admin/ProductResource.php"'}

The form and the table stay as they are. They only hold the product's name here, because that's all the team edits and searches for.

## Defining an infolist

:::rust
Your resource's `infolist` method receives an `Infolist` for the model. Pass the entries to `components` in the order you want them to appear. You may pass up to 32 in one tuple, and a section or a grid counts as one.

Each entry names the column it reads. The compiler checks that the column holds the right kind of value. For example, it accepts `money` on a price and rejects it on a name.
:::

:::go
Pass a function to the resource's `Infolist` method. It receives an empty model, called a probe. Give `entries.New` the entries in the order you want them to appear.

A pointer such as `&p.Price` tells Halogen which field to read. When the panel registers, Halogen checks that the field holds the right kind of value. For example, it accepts `Date` on the day a sale starts and rejects it on a name.
:::

:::php
Your resource's `infolist` method receives the columns of the model and returns an `Infolist`. Pass the entries to `Infolist::make` in the order you want them to appear.

Each entry takes the column it reads, such as `$product->price`. When the panel starts, Halogen checks that the column exists and that the entry can show it. For example, it accepts a [color entry](color-and-progress-entries.md) on a text and rejects it on a number.
:::

You may arrange the entries in the [sections and tabs](../forms/sections.md) or the [grids and groups](../forms/layout.md) that a form uses. See [entries](entries.md#arranging-entries-in-columns) for the number of columns.

## How an entry differs from a field

A field takes part in validation and saving. An entry only reads a value, so the browser never sends one back. This lets you show a calculated margin without accepting a margin from the user.

An entry can also read other records, such as the customer of an order. Halogen then checks the :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] ability of the related resource and applies its query scope. A user who can't list those records receives none of them.

These checks come from the resource you register for the related model. Without one, Halogen loads the relationship as it is.

## Where you may use an infolist

- **The View page.** The whole infolist appears there, as in the example above.
- **A confirmation.** Pass :rust[an infolist]:go[a function that returns an infolist]:php[a function that returns an infolist] to the :rust[`content`]:go[`Content`]:php[`content`] method of a [record action](../actions/modals.md#showing-the-record). The modal shows it above the action's own fields. Only use values of the record itself, because a modal can't load relationships or lazy sections.
- **A form.** You may place a [single entry between the fields](entries.md#using-an-entry-in-a-form), such as the date an order was placed.

:::rust
You may also pass an infolist to the table's `expand` method, and each row [opens to show it](../tables/layout.md#expanding-a-row).
:::

:::go
You may also pass an infolist to the table's `Expand` method, and each row [opens to show it](../tables/layout.md#expanding-a-row).
:::

:::rust
In a table or an action, start the infolist yourself with `Infolist::new()` and add the entries to it. If you want to check an infolist in a test, `to_schema` returns the description of it that the browser receives.
:::

## Choosing an entry

Start with the [methods all entries share](entries.md), such as labels, links and access. Then choose an entry for each value:

- For text, dates, amounts and lists, use a [text entry](text-entry.md). It can also show a related or calculated value.
- For a status or a yes or no answer, use an [icon entry](icon-entry.md).
- For photos, use an [image entry](image-entry.md).
- For PDFs, recordings and other files, use a [file entry](file-entry.md).
- For a color:rust[ or a number with a target]:go[ or a number with a target], use a :rust[[color or progress entry](color-and-progress-entries.md)]:go[[color or progress entry](color-and-progress-entries.md)]:php[[color entry](color-and-progress-entries.md)].:rust[ For numbers over time, such as orders per month, use a [sparkline entry](sparkline-entry.md).]:go[ For numbers over time, such as orders per month, use a [sparkline entry](sparkline-entry.md).]
- For JSON or a table of specifications, use a [code or key-value entry](code-and-key-value-entries.md).
- For a customer's orders or addresses, use a [repeatable entry](repeatable-entry.md).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Infolist | `infolist` on the resource | `Infolist` on the resource | `infolist` on the resource | Give the View page its own layout. |
| Entries | `Infolist::new`, `components` | `entries.New` | `Infolist::make`, `components` | Start an infolist and add the entries in order. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Set how many columns the entries share. |
