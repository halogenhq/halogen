---
title: MorphToSelect
description: MorphToSelect picks the type of a polymorphic relationship's record, then searches the records of that type.
type: reference
related:
  - forms/relationship-select
  - forms/repeater
  - forms/dependent-options
  - testing/forms
prerequisites:
  - forms/form-state
filament: MorphToSelect
---

`MorphToSelect` writes the type and the key of a polymorphic relationship together: the user picks a type, then one of its records.

## Usage

A banner on the store's home page opens a product or a category. Both implement the interface that the banner's `morph_to` relationship holds:

::include[../../../go/examples/shop/docs/forms/morph-to-select/models/banner.go#forms/morph-to-select/banner-model]{meta='title="models/banner.go"'}

`form.NewMorphToSelect` takes a pointer to the relationship's field and a `form.NewMorphToSelectType` for each model, in the order the form offers them. Each type names its title column. The form shows **Product** and **Category** in one select, and searches the chosen type's names in the other:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/banner-form]{meta='title="admin/banners.go"'}

**Binds to:** a `morph_to` relationship, whose type and key are the model's columns named after it, `target_type` and `target_id`, or in a list's items, the item's fields of those JSON names. List each model in `laravel.Options.Morphs` too, or Laravel can't read the rows that name it.

**Checked at boot:** the relationship is a `morph_to` with both columns, the select offers at least one type and no type twice, each type's model implements the relationship's interface, its key fits the key column, its title is one of its columns, and the panel has a resource for it.

<details>
<summary>Boot error</summary>

For a banner that offers customers, which don't implement `BannerTarget`, the form's problem reads:

```text
the target relationship's select: models.Customer isn't a models.BannerTarget, which the relationship holds: give it the methods of the interface, and list it in laravel.Options.Morphs
```

</details>

Each type's resource bounds the records that the type offers with its policy and query scope. A user whom the resource's policy doesn't let list its records finds none, and the field's options route answers `403`.

The search waits for a type. Changing the type clears the record, since a key belongs to one model. A save checks the pair again: it accepts a record that the chosen type offers, or the type and the key that the record already holds. Any other pair is an error on the key column.

The form of an attach action's join row can't hold a `MorphToSelect`, and neither can a layout over one related record. The panel fails to boot.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Shared label](#label) | `Label` | Words or a catalog's label | Names the relationship and the search. |
| [Empty search text](#placeholder) | `Placeholder` | Words or a catalog's label | Shows text in the empty search. |
| [Required record](#required) | `Required`, `RequiredOn`, `RequiredWhen` | Nothing, operations, an expression | Requires a record. |
| [Who sees and changes it](#access) | `VisibleFor`, `EditableFor` | A policy ability | Hides or locks both selects. |
| [Locked selects](#locked) | `ReadOnly`, `DisabledOn`, `DisabledWhen` | Nothing, operations, an expression | Keeps both columns as they are. |
| [Place and visibility](#place) | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder`, `HiddenOn`, `VisibleWhen`, `HiddenWhen` | As on any layout | Places or hides both selects. |
| [Type label](#type-label) | `MorphToSelectType.Label` | Words or a catalog's label | Names a type. |
| [Restricted records](#type-query) | `MorphToSelectType.QueryFunc` | `func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]` | Narrows a type's records. |
| [Search columns](#type-search) | `MorphToSelectType.SearchableColumns` | Column names of the type's model | Searches those columns. |
| [Option contents](#type-options) | `MorphToSelectType.OptionLabelFunc`, `OptionDescriptionFunc`, `OptionImageFunc` | `func(ctx context.Context, record *R) string`, and `func(record *R) string` for the image | Formats each option. |
| [Records per load](#type-limit) | `MorphToSelectType.OptionsLimit` | `int` | Sets the page size. |
| [Selection from a table](#type-table-select) | `MorphToSelectType.TableSelect` | Nothing | Opens the type's table. |
| [Creating and editing a record](#type-option-forms) | `MorphToSelectType.CreateOptionForm`, `EditOptionForm` | Nothing | Creates or edits a record of the type. |

[Field basics](field-basics.md) explains the settings that the fields share.

## The relation

These settings reach both selects, so a save writes both columns or neither.

### Shared label [#label]

`Label` names the pair and the search of its records. Without it, the relationship's name gives the label: `target` reads as **Target**.

[`MorphToSelect.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Label)

### Empty search text [#placeholder]

`Placeholder` replaces the search's own text while no record is chosen.

[`MorphToSelect.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Placeholder)

### Required record [#required]

Two fields that aren't pointers always require a record. When both are pointers, the pair may stay empty, and filling one requires the other. `Required` asks for a record on Create and Edit, `RequiredOn` on the operations that it names, and `RequiredWhen` while an [expression](expressions.md) holds.

[`MorphToSelect.Required` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Required)

### Who sees and changes it [#access]

`VisibleFor` leaves the relationship and its record out of the page for a user whom the ability denies, and the server neither validates nor writes it. `EditableFor` shows it read-only to that user. [Control who sees and changes a field](../../users-and-access/authorization.md#field-authorization) covers both.

[`MorphToSelect.VisibleFor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.VisibleFor)

### Locked selects [#locked]

`ReadOnly` shows the record without its controls. `DisabledOn` and `DisabledWhen` disable the controls. Locked selects submit nothing, and the server writes neither column.

[`MorphToSelect.ReadOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.ReadOnly)

### Place and visibility [#place]

The pair takes one place in its [grid](../layouts/compose.md), where the record's select takes two thirds of the row. Where one row can't hold both selects, they stack. A hidden relationship submits neither column.

[`MorphToSelect.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.ColumnSpan)

## Each type

A type has its own label, query, options and modals. This one offers the active products, searched by name or SKU, with the SKU under each name:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/active-products]{meta='title="admin/banners.go"'}

### Type label [#type-label]

`Label` names the type in its select. Without it, the model's morph name does: `blog_post` reads as **Blog post**.

[`MorphToSelectType.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.Label)

### Restricted records [#type-query]

`QueryFunc` narrows the type's records within their resource's scope, for the request's context and its user. A save can't choose a record outside the query, though a record keeps the one that it already holds.

[`MorphToSelectType.QueryFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.QueryFunc)

### Search columns [#type-search]

`SearchableColumns` searches the columns that it names in place of the title column.

[`MorphToSelectType.SearchableColumns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.SearchableColumns)

### Option contents [#type-options]

`OptionLabelFunc` replaces the title. `OptionDescriptionFunc` adds a line under it, and `OptionImageFunc` an image before it, from the URL that it returns.

[`MorphToSelectType.OptionLabelFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.OptionLabelFunc)

### Records per load [#type-limit]

A type loads 50 records at a time, ordered by title. `OptionsLimit` changes that number.

[`MorphToSelectType.OptionsLimit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.OptionsLimit)

### Selection from a table [#type-table-select]

`TableSelect` adds a button that opens the type's resource's table in a dialog, while the type is chosen. Here the products open in their table, and a category is created or edited in place:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/type-modals]{meta='title="admin/banners.go"'}

The rows are the records that the type offers, under its resource's policy and scope and the type's `QueryFunc`. The dialog works as a [relationship select's](relationship-select.md#table_select) does: **Choose** writes the record to the field. The button shows to users who may list the type's records and change the field, and the table's route answers `403` for a type without it.

[`MorphToSelectType.TableSelect` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.TableSelect)

### Creating and editing a record [#type-option-forms]

`CreateOptionForm` adds a button that opens the type's resource's create form, for users whom its policy lets create, and saving it chooses the new record. `EditOptionForm` opens the chosen record in the same resource's form, for users whom its policy lets update that record. Both save through the type's resource, with its validation, hooks and events, and the select labels the record as the type's search does.

A type opens these modals in a resource's own fields. The boot refuses them in a list's items, in the form of a page, among a dashboard's filters and in an action's modal, and refuses `CreateOptionForm` and `EditOptionForm` in a relation manager's form, as it does [a relationship select's](relationship-select.md#creating-and-editing-the-related-record).

[`MorphToSelectType.CreateOptionForm` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.CreateOptionForm)

## In a list's items [#in-items]

The items of a [repeater](repeater.md) and the blocks of a [builder](builder.md) hold a `MorphToSelect` over a relationship field of their own. The home page's carousel keeps its slides in a JSON column, and each slide opens a product or a category. The slide declares the relationship as a model does, beside its two fields:

::include[../../../go/examples/shop/docs/forms/morph-to-select/models/carousel.go#forms/morph-to-select/carousel-model]{meta='title="models/carousel.go"'}

The item form takes the select as a resource's form does:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/carousel-form]{meta='title="admin/carousels.go"'}

Each item searches the records of the type that it holds, so the search of the second slide sends its own type as `parent` to `slides.target_id`. The edit page labels each slide's record with its type, since a product and a category may share a key. A save checks each item's pair under the type's resource, and reports an invalid one on that item's key, as `slides.1.target_id`. An item keeps a pair that one of the record's items already holds, wherever the save moves it.

A [has-many repeater's](repeater.md#repeaterhas_many) items take the select over the related model's `morph_to` relationship, and save its two columns with the rest of the record.

A type in an item opens no modal: `TableSelect`, `CreateOptionForm` and `EditOptionForm` stop the boot there, as a relationship select's option modals do.

<details>
<summary>Boot error</summary>

For a slide's type that opens the products' table, the problem reads:

```text
the slides repeater's items can't open a modal from the target_id select, which only a resource's form does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect
```

</details>

## Testing

Submit both columns in a [form test](../testing/forms.md), with the type as `model.MorphName[models.Product]()`. Send a product's key with the category type too, and expect an error on `target_id`. To test the search, request the field's options route with the type's morph name as `parent`: `/admin/banners/fields/target_id/options?parent=product&search=desk`. The table and the option forms take `parent` too: `/admin/banners/fields/target_id/table?parent=product` and `/admin/banners/fields/target_id/option-form?parent=category`.

In a list's items, request the options of the item field's path, `/admin/carousels/fields/slides.target_id/options?parent=product`, and expect a save's error under the item's path, as `slides.0.target_id`.

## See also

- Reference: [Relationship selects](relationship-select.md)
- Reference: [Repeater](repeater.md)
- How-to: [Make options follow other fields](dependent-options.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test forms](../testing/forms.md)
