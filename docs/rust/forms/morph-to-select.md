---
title: MorphToSelect
description: MorphToSelect picks the type of a polymorphic relation's record, then searches the records of that type.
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

`MorphToSelect` writes the type and the key of a polymorphic relation together: the user picks a type, then one of its records.

## Usage

A banner on the store's home page opens a product or a category. Its model lists both in a `#[morph]` enum and holds the relation's two columns:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/banner-model]{meta='title="src/models/banner.rs"'}

`MorphToSelect::new` takes the type column, the key column and a `MorphToSelectType` for each model, in the order the form offers them. Each type names its title column. The form shows **Product** and **Category** in one select, and searches the chosen type's names in the other:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/banner-form]{meta='title="src/admin/resources/banners.rs"'}

**Binds to:** the two columns of a `#[morph_to]` relation, a `MorphType` and its key, or an `Option` of each. In a list's items, the item's two fields of those types.

**Compiles only on:** a key column of the enum's key type, and types of the models that the enum lists. Each title is a `String` or `Option<String>` column of its own model.

Each type needs its model's resource in the panel, whose policy and query scope bound the records that it offers. The panel fails to boot without that resource, and when two types are of one model. A user whom the resource's policy doesn't let list its records finds none, and the field's options route answers `403`.

The search waits for a type. Changing the type clears the record, since a key belongs to one model. A save checks the pair again: it accepts a record that the chosen type offers, or the type and the key that the record already holds. Any other pair is an error on the key column.

The form of an attach action's join row can't hold a `MorphToSelect`, and neither can a layout over one related record. The panel fails to boot.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Shared label](#label) | `label` | `impl Into<Label>` | Names the relation and the search. |
| [Empty search text](#placeholder) | `placeholder` | `impl Into<Label>` | Shows text in the empty search. |
| [Required record](#required) | `required`, `required_on`, `required_when` | Nothing, an `Operation`, an `Expression` | Requires a record. |
| [Who sees and changes it](#access) | `visible_for`, `editable_for` | A policy ability | Hides or locks both selects. |
| [Locked selects](#locked) | `read_only`, `disabled_on`, `disabled_when` | Nothing, an `Operation`, an `Expression` | Keeps both columns as they are. |
| [Place and visibility](#place) | `column_span`, `column_span_full`, `column_start`, `column_order`, `hidden_on`, `visible_when`, `hidden_when` | As on any field | Places or hides both selects. |
| [Type label](#type-label) | `MorphToSelectType::label` | `impl Into<Label>` | Names a type. |
| [Restricted records](#type-query) | `MorphToSelectType::query_with` | `Fn(Builder<R>, &U) -> Builder<R>` | Narrows a type's records. |
| [Search columns](#type-search) | `MorphToSelectType::searchable_columns` | Text columns of the type's model | Searches those columns. |
| [Option contents](#type-options) | `MorphToSelectType::option_label_with`, `option_description_with`, `option_image_with` | A closure over the record | Formats each option. |
| [Records per load](#type-limit) | `MorphToSelectType::options_limit` | `u64` | Sets the page size. |
| [Selection from a table](#type-table-select) | `MorphToSelectType::table_select` | Nothing | Opens the type's table. |
| [Creating and editing a record](#type-option-forms) | `MorphToSelectType::create_option_form`, `edit_option_form` | Nothing | Creates or edits a record of the type. |

[Field basics](field-basics.md) explains the settings that the fields share.

## The relation

These settings reach both selects, so a save writes both columns or neither.

### Shared label [#label]

`label` names the pair and the search of its records. Without it, the type column gives the name: `target_type` reads as **Target**.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.label)

### Empty search text [#placeholder]

`placeholder` replaces the search's own text while no record is chosen.

[`placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.placeholder)

### Required record [#required]

Two columns that take no null always require a record. When both are `Option`s, the pair may stay empty, and filling one requires the other. `required` asks for a record on Create and Edit, `required_on` on one operation, and `required_when` while an [expression](expressions.md) holds.

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.required)

### Who sees and changes it [#access]

`visible_for` leaves the relation and its record out of the page for a user whom the ability denies, and the server neither validates nor writes it. `editable_for` shows it read-only to that user. [Control who sees and changes a field](../../users-and-access/authorization.md#field-authorization) covers both.

[`visible_for` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.visible_for)

### Locked selects [#locked]

`read_only` shows the record without its controls. `disabled_on` and `disabled_when` disable the controls. Locked selects submit nothing, and the server writes neither column.

[`read_only` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.read_only)

### Place and visibility [#place]

The pair takes one place in its [grid](../layouts/compose.md), where the record's select takes two thirds of the row. Where one row can't hold both selects, they stack. A hidden relation submits neither column.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelect.html#method.column_span)

## Each type

A type has its own label, query, options and modals. This one offers the active products, searched by name or SKU, with the SKU under each name:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/active-products]{meta='title="src/admin/resources/banners.rs"'}

### Type label [#type-label]

`label` names the type in its select. Without it, the model's morph name does: `blog_post` reads as **Blog post**.

[`MorphToSelectType::label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.label)

### Restricted records [#type-query]

`query_with` narrows the type's records within their resource's scope. A save can't choose a record outside the query, though a record keeps the one that it already holds.

[`query_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.query_with)

### Search columns [#type-search]

`searchable_columns` searches its columns in place of the title column. One call takes columns of one Rust type, so a `String` column and an `Option<String>` column take a call each.

[`searchable_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.searchable_columns)

### Option contents [#type-options]

`option_label_with` replaces the title. `option_description_with` adds a line under it, and `option_image_with` an image before it, each from an `Option<String>` that `None` leaves out.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.option_label_with)

### Records per load [#type-limit]

A type loads 50 records at a time, ordered by title and then by key. `options_limit` changes that number.

[`options_limit` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.options_limit)

### Selection from a table [#type-table-select]

`table_select` adds a button that opens the type's resource's table in a dialog, while the type is chosen. Here the products open in their table, and a category is created or edited in place:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/type-modals]{meta='title="src/admin/resources/banners.rs"'}

The rows are the records that the type offers, under its resource's policy and scope and the type's `query_with`. The dialog works as a [relationship select's](relationship-select.md#table_select) does: **Choose** writes the record to the field. The button shows to users who may list the type's records and change the field, and the table's route answers `403` for a type without it.

[`MorphToSelectType::table_select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.table_select)

### Creating and editing a record [#type-option-forms]

`create_option_form` adds a button that opens the type's resource's create form, for users whom its policy lets create, and saving it chooses the new record. `edit_option_form` opens the chosen record in the same resource's form, for users whom its policy lets update that record. Both save through the type's resource, with its validation, hooks and events, and the select labels the record as the type's search does.

A type opens these modals in a resource's own fields. The boot refuses them in a list's items, in the form of a page, among a dashboard's filters and in an action's modal, and refuses `create_option_form` and `edit_option_form` in a relation manager's form, as it does [a relationship select's](relationship-select.md#creating-and-editing-the-related-record).

[`MorphToSelectType::create_option_form` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MorphToSelectType.html#method.create_option_form)

## In a list's items [#in-items]

The items of a [repeater](repeater.md) and the blocks of a [builder](builder.md) hold a `MorphToSelect` over two fields of their own. The home page's carousel keeps its slides in a JSON column, and each slide opens a product or a category:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/carousel-model]{meta='title="src/models/carousel.rs"'}

The item form takes the select as a resource's form does:

::include[../../../rust/examples/shop/docs/forms-fields/src/morph_to_select.rs#forms/morph-to-select/carousel-form]{meta='title="src/admin/resources/carousels.rs"'}

Each item searches the records of the type that it holds, so the search of the second slide sends its own type as `parent` to `slides.target_id`. The edit page labels each slide's record with its type, since a product and a category may share a key. A save checks each item's pair under the type's resource, and reports an invalid one on that item's key, as `slides.1.target_id`. An item keeps a pair that one of the record's items already holds, wherever the save moves it.

A [has-many repeater's](repeater.md#repeaterhas_many) items take the select over the related model's `#[morph_to]` columns, and save them through its setters with the rest of the record.

A type in an item opens no modal: `table_select`, `create_option_form` and `edit_option_form` stop the boot there, as a relationship select's option modals do.

## Testing

Submit both columns in a [form test](../testing/forms.md), with the type as `MorphType::of::<Product>()`. Send a product's key with the category type too, and expect an error on `target_id`. To test the search, request the field's options route with the type's morph name as `parent`: `/admin/banners/fields/target_id/options?parent=product&search=desk`. The table and the option forms take `parent` too: `/admin/banners/fields/target_id/table?parent=product` and `/admin/banners/fields/target_id/option-form?parent=category`. On the test kit's panel, set it with `query([("parent", "category")])` before `option_form`, `create_option`, `edit_option_form` or `update_option`.

In a list's items, request the options of the item field's path, `options::<CarouselResource>(FieldPath::item(Carousel::slides, Slide::target_id))` after `query([("parent", "product")])`, and expect a save's error under the item's path, as `slides.0.target_id`.

## See also

- Reference: [Relationship selects](relationship-select.md)
- Reference: [Repeater](repeater.md)
- How-to: [Make options follow other fields](dependent-options.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test forms](../testing/forms.md)
