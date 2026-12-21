---
title: Infolists
description: Display record details through typed read-only entries on View pages, in action modals and beside form fields.
type: explanation
related:
  - infolists/entry-basics
  - infolists/text-entry
  - resources/view-page
  - layouts/section-and-fieldset
  - testing/resources
prerequisites:
  - resources
filament: Infolist
---

An infolist shows the facts that a user needs before a decision, through typed read-only entries. For a product, that might be a stack of photos, the category and the price. Choose a View page for the whole record, an action modal for a review step, or a single entry beside an editable field.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

## An infolist in a resource

Declare the entries in the resource's `Infolist`, over the model's probe as a form's fields are. The form edits the name and the table searches it, while the infolist gives the View page its read-only details. The policy's `View` ability, or `Update` without one, decides who reads them.

::include[../../../go/examples/shop/docs/infolists/index/admin/products.go#infolists/index/2]{meta='title="admin/products.go"'}

The photos span the grid. The status badge takes its words and colors from `table.ValueLabel` and `table.ValueColor` pairs. The category entry follows the `Category` relationship to read its name. The price and the stock take different number formats.

## Values and layouts

[Entries](entry-basics.md) take pointers to the model's fields, and the boot holds each option to its field's type. A [TextEntry](text-entry.md) with a date format over a field that isn't a `time.Time` or a `date.Date` fails the boot, and `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the name entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

An infolist lays its entries out in the form's Section, Fieldset, Group, Grid, Flex and Tabs. Its outer grid has two columns from a medium container.

## Delivery choices

On View, the infolist takes the place of a read-only form. The first response holds the route key, the title and the values of the entries that the user may see. Other attributes of the model stay on the server. A lazy section asks for its values when it enters view. An entry's or a layout's `VisibleFor` removes a denied value before the page is written.

A record action shows an infolist above its fields with `Content(func(p *M) *entries.Infolist { … })`, as [Ask for input in a modal](../../actions/modals.md) shows. The modal shows it at once, so it holds no lazy section and no relationship entry. In a form, an entry shows a value without joining validation or the save. Aggregates, repeatable entries and [images](image-entry.md) show on the View page alone.

## Why it works this way

Halogen uses Filament's entry names and holds each option to the type of the field it reads. Keeping display state apart from editable input keeps facts out of write payloads. Sending only the declared state lets the server withhold data before the renderer receives it.

## Guides

- [Add a View page](../resources/view-page.md) for a record summary.
- [Ask for input in a modal](../../actions/modals.md) when the user must also submit a decision.

## Reference

- [Entry basics](entry-basics.md) covers labels, access, placement and entries in forms.
- [TextEntry](text-entry.md) formats text, dates, amounts and related values.
- [IconEntry](icon-entry.md) pairs symbols with readable labels.
- [ProgressEntry](progress-entry.md) draws a number as a bar toward its maximum.
- [ImageEntry](image-entry.md) resolves photos and gives them text alternatives.
- [ColorEntry](color-entry.md) shows swatches and their CSS values.
- [CodeEntry](code-entry.md) displays code or JSON.
- [KeyValueEntry](key-value-entry.md) presents a map in two columns.
- [RepeatableEntry](repeatable-entry.md) repeats entries for each related record or JSON item.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Grid, Flex and container sizes](../layouts/grid-and-flex.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
