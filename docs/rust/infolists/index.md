---
title: Infolists
description: Display record details through typed read-only entries on View pages, in action modals and beside form fields.
type: explanation
related:
  - infolists/entry-basics
  - infolists/text-entry
  - resources/pages
  - layouts/section-and-fieldset
  - testing/resources
prerequisites:
  - resources
filament: Infolist
---

Use an infolist to show the facts a user needs before making a decision. For a product, that might be a stack of photos, the category and the price. Choose a View page for the full record, an action modal for a review step or a single entry beside an editable field.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

## An infolist in a resource

This `ProductResource` gives each page a different job. The form edits the name and the table searches it. The `infolist` method takes and returns `Infolist<Product>` and supplies the read-only details. `ProductPolicy::view` controls who reads them.

::include[../../../rust/examples/shop/docs/infolists/src/index.rs#infolists/index/2]{meta='title="src/admin/resources/products.rs"'}

The photos span the grid. The status badge takes labels and colours from `ProductStatus`. The category entry follows `Product::category` to read the name. Price and stock use different number formats.

## Values and layouts

Choose an entry for the type of its column. Numeric columns support money, temporal columns support dates and text supports rich formatting. The compiler rejects incompatible options.

The outer grid starts with two columns. Organize entries with the same Section, Fieldset, Group, Grid, Flex and Tabs components you use in forms.

## Delivery choices

On View, the infolist takes the place of a read-only form. The first response includes the route key, title and permitted entry values. Lazy sections request their state as they enter view. Entry and layout policies can withhold values before serialization.

Use `ActionDefinition::content` to show an infolist above modal fields. In a form, supported entries display values without joining validation or the save. Relationships and images need the View loading path.

## Why it works this way

Halogen uses Filament's entry names and ties each builder to a Rust value type. That lets you discover compatible formatters while writing the resource. Keeping display state separate also lets the server send a fact for review without making it writable.

## Guides

- [Add a View page](../../resources/pages.md#view-page) for a record summary.
- [Ask for input in a modal](../actions/modals.md) when the user must also submit a decision.

## Reference

- [Entry basics](entry-basics.md) covers labels, access, placement and form support.
- [TextEntry](text-entry.md) formats text, dates, amounts and related values.
- [IconEntry](icon-entry.md) pairs symbols with readable labels.
- [ProgressEntry](progress-entry.md) draws a number as a bar toward its maximum.
- [ImageEntry](image-entry.md) resolves photos and supplies text alternatives.
- [ColorEntry](color-entry.md) shows swatches and their CSS values.
- [CodeEntry](code-entry.md) displays code or JSON.
- [KeyValueEntry](key-value-entry.md) presents a map in two columns.
- [RepeatableEntry](repeatable-entry.md) repeats entries for each related record or JSON item.

## See also

- Explanation: [What the compiler and the boot check catch](../concepts/type-safety.md)
- Reference: [Section, Fieldset and Group](../layouts/section-and-fieldset.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
