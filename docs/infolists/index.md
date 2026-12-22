---
title: Infolists
description: Choose what users see on a record’s View page, in a confirmation modal or alongside editable fields.
type: explanation
related:
  - infolists/entry-basics
  - resources/pages
  - actions/modals
  - test-and-deploy/test-resources
prerequisites:
  - resources
filament: Infolist
api:
  rust: halogen::entries::Infolist
  go: halogenhq.dev/halogen/entries.Infolist
---

An infolist arranges read-only entries for one record. By default, a resource’s [View page](../resources/pages.md) shows its form read-only. Give the resource an infolist when reading the record calls for a different set of values or a different layout.

## What belongs on View

In Shop, a catalog editor can find a product by name and correct its spelling. Someone checking a listing before publication needs the photos, status, category, price and stock together. Keep the name in the table and form. Declare the review layout in :rust[`ResourceHooks::infolist`]:go[`Resource.Infolist`].

::include[../../rust/examples/shop/docs/infolists/src/index.rs#infolists/index/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/index/admin/products.go#infolists/index/2]{meta='title="admin/products.go"'}

Choose the smallest place that gives the user enough context.

- Use View to read the full summary. Group entries with the same [layout components](../forms/layout.md) as a form.
- For a [confirmation](../actions/modals.md), pass an infolist to the record action’s :rust[`content`]:go[`Content`]. The modal shows it above the inputs. Use values on the record itself. Relationship entries and lazy sections need a separate loading step that the modal doesn’t support.
- To show when an order was created while editing its number, put a [single entry beside the field](entry-basics.md#entries-in-forms).

## Why entries are separate from fields

A field participates in validation and saving. An entry only reads a value. You can show a calculated margin without adding an input or accepting a margin from the browser.

When an entry reads related records, the panel checks the related resource’s :rust[`view_any`]:go[`ViewAny`] ability and applies its query scope. A user who can’t list those records receives none of them. Without a registered resource for the related model, the panel loads the relationship without those checks.

Halogen uses Filament’s entry names. The type of the value determines which formats apply. :rust[The compiler checks a typed column against its format.]:go[The panel resolves pointers on a model probe and checks their formats at boot.] For example, formatting an order number as a date fails even if the string looks like a date.

## Choose an entry

Start with [Entry basics](entry-basics.md) for layout, access and actions.

- [TextEntry](text-entry.md) formats amounts, dates and lists, including values from related records.
- Use an [icon](icon-entry.md#icon-entry) for status, a [photo](icon-entry.md#image-entry) for a product, a [swatch](icon-entry.md#color-entry) for a color, a [bar](icon-entry.md#progress-entry) for stock against capacity or a [sparkline](icon-entry.md#sparkline-entry) for orders over time.
- Show [source code](icon-entry.md#code-entry) when the text itself matters. Use [key-value pairs](icon-entry.md#key-value-entry) for specifications.
- [RepeatableEntry](repeatable-entry.md) gives each order or address its own card or table row.
