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

An infolist shows record facts through typed read-only entries. Use it for a resource's View page, for details above an action modal's fields, or for display entries beside editable inputs.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

## An infolist in a resource

Declare the entries in the resource's `Infolist`, over the model's probe as a form's fields are. The policy's `View` ability, or `Update` without one, controls access to this product page:

::include[../../../go/examples/shop/docs/infolists/index/admin/products.go#infolists/index/2]{meta='title="admin/products.go"'}

## Values and layouts

Entries take pointers to the model's fields, and the boot check holds each option to its field's type: a date format on a field that isn't a `time.Time` or a `date.Date` fails the boot with the infolist's problem, which `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the name entry shows a value of type string as a date, which only a time.Time or a date.Date column holds
```

Infolists share the form's Section, Fieldset, Group, Grid, Flex and Tabs; their outer grid defaults to two columns from a medium container.

The initial record contains route and title values together with the non-lazy entry state. Other model attributes remain on the server. An entry's or a layout's `VisibleFor` removes denied values before the page is written. Lazy sections request their values separately when they enter view.

## Delivery choices

On View, an infolist replaces the read-only form display. A record action can declare `Content(func(p *M) *entries.Infolist { … })` above its input fields, which shows at once, so it has no lazy section and no relationship entry. Entries in forms display facts without validation or saving. Relationship entries and image entries need View loading; the entry references explain their restrictions.

## Why it works this way

Halogen uses Filament's entry vocabulary while making the declared value type determine the available options. Separating entry state from editable input keeps facts out of write payloads. Sending only declared state also lets the server withhold data before the renderer receives it.

## Guides

- [Add a View page](../resources/view-page.md)

## Reference

- [IconEntry](icon-entry.md): mapped and boolean icons.
- [ColorEntry](color-entry.md): swatches with color text.
- [CodeEntry](code-entry.md): code and JSON.
- [KeyValueEntry](key-value-entry.md): maps with labelled columns.
- [RepeatableEntry](repeatable-entry.md): schemas over related or JSON items.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Grid, Flex and container sizes](../layouts/grid-and-flex.md)
- How-to: [Add a View page](../resources/view-page.md)
