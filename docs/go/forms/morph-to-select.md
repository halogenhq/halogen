---
title: MorphToSelect
description: MorphToSelect picks the type of a polymorphic relationship's record, then searches the records of that type.
type: reference
related:
  - forms/relationship-select
  - forms/dependent-options
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: MorphToSelect
---

`MorphToSelect` writes a polymorphic relationship's type and key together: the user picks a type, then one of its records.

## Usage

A banner on the store's home page opens a product or a category. Both implement the interface that its `morph_to` relationship holds:

::include[../../../go/examples/shop/docs/forms/morph-to-select/models/banner.go#forms/morph-to-select/banner-model]{meta='title="models/banner.go"'}

Pass a pointer to the relationship and a `NewMorphToSelectType` for each model, with its title column. The form shows **Product** and **Category** in one select and searches the chosen type's names in the other:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/banner-form]{meta='title="admin/banners.go"'}

**Binds to:** a `morph_to` relationship, whose type and key columns are the fields named after it, `TargetType` and `TargetID`. List each model in `laravel.Options.Morphs` too, or Laravel can't read the rows that name it.

**Checked at boot:** each type implements the relationship's interface, its key fits the key column, its title is one of its columns, and the panel has a resource for its model.

<details>
<summary>Boot error</summary>

For a banner that offers customers, which don't implement `BannerTarget`, the form's problem reads:

```text
the target relationship's select: models.Customer isn't a models.BannerTarget, which the relationship holds: give it the methods of the interface, and list it in laravel.Options.Morphs
```

</details>

Each type's resource bounds its records with its policy and query scope. A user whom it doesn't let list them finds none, and the options route answers `403`.

The search waits for a type. Changing the type clears the record, since a key belongs to one model. The server checks the pair again on save: it accepts a record that the type offers, or the type and the key that the record already holds. Any other pair is an error on the key column.

A repeater's or a builder's items can't hold a `MorphToSelect`, and neither can the form of an attach action's join row. The panel fails to boot.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Shared label](#label) | `Label` | Words or a catalog's label | Names the relationship and the search. |
| [Empty search text](#placeholder) | `Placeholder` | Words or a catalog's label | Shows text in the empty search. |
| [Required record](#required) | `Required`, `RequiredOn`, `RequiredWhen` | None, operations, an expression | Requires a record. |
| [Who sees and changes it](#access) | `VisibleFor`, `EditableFor` | A policy ability | Hides or locks both selects. |
| [Locked selects](#locked) | `ReadOnly`, `DisabledOn`, `DisabledWhen` | None, operations, an expression | Keeps both columns as they are. |
| [Place and visibility](#place) | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder`, `HiddenOn`, `VisibleWhen`, `HiddenWhen` | As on any layout | Places or hides both selects. |
| [Type label](#type-label) | `MorphToSelectType.Label` | `string` | Names a type. |
| [Restricted records](#type-query) | `MorphToSelectType.QueryFunc` | `func(ctx context.Context, query *model.Builder[R], user *U) *model.Builder[R]` | Narrows a type's records. |
| [Search columns](#type-search) | `MorphToSelectType.SearchableColumns` | Columns of the type's model | Searches those columns. |
| [Option contents](#type-options) | `MorphToSelectType.OptionLabelFunc`, `OptionDescriptionFunc`, `OptionImageFunc` | `func(record *R) string` | Formats each option. |
| [Records per load](#type-limit) | `MorphToSelectType.OptionsLimit` | `int` | Sets the page size. |

[Field basics](field-basics.md) explains the settings that other fields share.

## The relation

These settings reach both selects, so a save writes both columns or neither.

### Shared label [#label]

`Label` names the pair and the search of its records. Without it, the relationship gives the name: `Target` reads as “Target”.

[`MorphToSelect.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Label)

### Empty search text [#placeholder]

`Placeholder` replaces the search's own text while no record is chosen.

[`MorphToSelect.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Placeholder)

### Required record [#required]

Columns that aren't pointers always require a record. Two pointers may both stay nil, and filling one requires the other. `Required` asks for a record on Create and Edit, `RequiredOn` on the operations that it names and `RequiredWhen` while an [expression](expressions.md) holds.

[`MorphToSelect.Required` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.Required)

### Who sees and changes it [#access]

`VisibleFor` leaves the relationship and its record out of the page for a user whom the ability denies. `EditableFor` shows it read-only. [Control who sees and changes a field](field-authorization.md) covers both.

[`MorphToSelect.VisibleFor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.VisibleFor)

### Locked selects [#locked]

`ReadOnly` shows the record without its controls. `DisabledOn` and `DisabledWhen` disable them. Locked selects submit nothing, and the server writes neither column.

[`MorphToSelect.ReadOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.ReadOnly)

### Place and visibility [#place]

The pair takes one place in its [grid](../layouts/compose.md). Where one row can't hold both selects, they stack. A hidden relationship submits neither column.

[`MorphToSelect.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelect.ColumnSpan)

## Each type

A type has its own label, query and options. This one offers the active products by name or SKU, with the SKU under each name:

::include[../../../go/examples/shop/docs/forms/morph-to-select/admin/banners.go#forms/morph-to-select/active-products]{meta='title="admin/banners.go"'}

### Type label [#type-label]

`Label` names the type in its select. Without it, the model's morph name does: `blog_post` reads as “Blog post”.

[`MorphToSelectType.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.Label)

### Restricted records [#type-query]

`QueryFunc` narrows the records within their resource's scope. A save can't choose a record outside the query, though the record keeps one that it already holds.

[`MorphToSelectType.QueryFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.QueryFunc)

### Search columns [#type-search]

`SearchableColumns` replaces the title column in the search.

[`MorphToSelectType.SearchableColumns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.SearchableColumns)

### Option contents [#type-options]

`OptionLabelFunc` replaces the title. `OptionDescriptionFunc` adds a line under it, and `OptionImageFunc` an image before it.

[`MorphToSelectType.OptionLabelFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.OptionLabelFunc)

### Records per load [#type-limit]

A type loads 50 records at a time, by title and then by key. `OptionsLimit` changes that number.

[`MorphToSelectType.OptionsLimit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MorphToSelectType.OptionsLimit)

## Testing

Submit both columns in a [form test](../testing/forms.md), the type as `model.MorphName[models.Product]()`. Send a product's key with the category type too, and expect an error on `target_id`. For the search itself, request the field's options route with the type's morph name as `parent`: `/admin/banners/fields/target_id/options?parent=product&search=desk`.

## See also

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Make options follow other fields](dependent-options.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test forms](../testing/forms.md)
