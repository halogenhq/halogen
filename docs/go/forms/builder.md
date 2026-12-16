---
title: Builder
description: Builder edits a JSON list of typed blocks, each with its own input form.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Builder
---

`Builder` lets users assemble an ordered page from several kinds of block in one JSON list.

## Usage

The categories' resource binds `form.NewBuilder` to a category's `Page`. The team combines a banner with an image, Markdown text and product cards. The page holds 20 blocks at most, and one banner.

::include[../../../go/examples/shop/docs/forms/builder/admin/categories.go#forms/builder/1]{meta='title="admin/categories.go"'}

Each block is a struct with a `type` and a `data` member. `Type` names the block, and `Data` holds the struct whose fields its form points into. A product card carries the product's belongs-to field beside its key, which its relationship select resolves:

::include[../../../go/examples/shop/models/catalog.go#forms/builder/2]{meta='title="models/catalog.go"'}

A stored block's `Data` reads back as its JSON decodes into the field's type, a `map[string]any` for an `any`.

**Binds to:** a `db.JSON[[]T]` field, or a pointer to one for a nullable column, whose struct `T` has a string field tagged `json:"type"` and a field tagged `json:"data"`.

**Checked at boot:** the column holds such a list, the builder has a block, no two blocks share a name, and the data field can hold each block's struct.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for a builder over a category's name:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its form: the form's component 1: the name builder writes a list of blocks, which its column, of type string, can't hold: use a db.JSON of a list of structs with a type and a data field
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Block declarations](#block) | `Block`, `form.NewBuilderBlock` | a `*form.BuilderBlock`, and a name with `func(block *B) []form.Component` | Registers a type and its form. |
| [Block label](#blocklabel) | `BuilderBlock.Label` | `string` or an `i18n.Label` | Names a type. |
| [Block icon](#blockicon) | `BuilderBlock.Icon` | `schema.Icon` | Identifies the type visually. |
| [Block group](#blockgroup) | `BuilderBlock.Group` | `string` or an `i18n.Label` | Groups picker choices. |
| [Per-type count](#blockmax_items) | `BuilderBlock.MaxItems` | `int` | Limits one type. |
| [Picker columns](#block_picker_columns) | `BlockPickerColumns` | `int` | Arranges picker choices. |
| [Picker width](#block_picker_width) | `BlockPickerWidth` | `schema.Width` | Limits the picker's width. |
| [Search input](#searchable) | `Searchable` | None | Filters the type list. |
| [Icons in headings](#block_icons) | `BlockIcons` | None | Repeats icons in headings. |
| [Headings without positions](#without_block_numbers) | `WithoutBlockNumbers` | None | Leaves out position numbers. |
| [Wrapped block headings](#without_block_label_truncation) | `WithoutBlockLabelTruncation` | None | Wraps long headings. |
| [Read-only block previews](#block_previews) | `BlockPreviews` | None | Shows values until editing. |
| [Add-button label](#add_action_label) | `AddActionLabel` | `string` or an `i18n.Label` | Names the add button. |
| [Add-button position](#add_action_alignment) | `AddActionAlignment` | `schema.Alignment` | Aligns the add button. |
| [Insertion between items](#add_between) | `AddBetween` | None | Inserts between blocks. |
| [Minimum count](#min_items) | `MinItems` | `int` | Requires a minimum count. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Caps the whole page. |
| [Copying items](#cloneable) | `Cloneable` | None | Duplicates a block. |
| [Folding items](#collapsible) | `Collapsible` | None | Allows folding. |
| [Initially folded items](#collapsed) | `Collapsed` | None | Starts folded. |
| [Insertion controls](#without_adding) | `WithoutAdding` | None | Hides add controls. |
| [Removal controls](#without_deleting) | `WithoutDeleting` | None | Hides removal controls. |
| [Confirmation before removal](#requires_delete_confirmation) | `RequiresDeleteConfirmation` | None | Confirms a removal. |
| [Fixed insertion order](#without_reordering) | `WithoutReordering` | None | Hides movement controls. |
| [Movement buttons](#reorderable_with_buttons) | `ReorderableWithButtons` | None | Offers movement buttons. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Bounds per-request work. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Removes the processing limit. |

[Field basics](field-basics.md) covers placement. [Validation rules](validation-rules.md) lists count and child errors.

## Blocks

Each block evaluates its expressions against its own data. A missing heading on the first banner fails at `page.0.data.heading`. A block of a type that the builder doesn't declare fails at its own path, such as `page.0`. Uploads and options name the field by its block's type, as `page.product.product_id`.

### Block declarations [#block]

`form.NewBuilderBlock` takes the block's name, the `type` that its items store, and a function over a probe of its struct. `models.PageBlockBanner` names the banner, whose form points into a `*models.BannerBlock`. The [item form restrictions](repeater.md#schema) apply. Two blocks of one name stop boot:

```text
the page builder has two types of block named banner
```

[`Builder.Block` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.Block)

### Block label [#blocklabel]

`Label` names a type in the picker and in the heading of each of its blocks. It replaces the label that the block's name gives.

[`BuilderBlock.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#BuilderBlock.Label)

### Block icon [#blockicon]

`Icon` pairs the type with an icon in the picker. The example gives the banner `schema.IconImage`.

[`BuilderBlock.Icon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#BuilderBlock.Icon)

### Block group [#blockgroup]

`Group` puts related types under one heading. Ungrouped choices come first, then the groups in the order they're declared.

[`BuilderBlock.Group` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#BuilderBlock.Group)

### Per-type count [#blockmax_items]

`MaxItems` on a block limits its type. After the first banner, the picker disables that choice. An extra banner that a request sends fails on `page`.

[`BuilderBlock.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#BuilderBlock.MaxItems)

## The picker

A builder with one type inserts it directly. With several, **Add a block** opens the picker, in the order the blocks are added.

### Picker columns [#block_picker_columns]

`BlockPickerColumns` lays the choices out in columns. A group stays together in one column.

[`Builder.BlockPickerColumns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.BlockPickerColumns)

### Picker width [#block_picker_width]

This category form gives each block one field. It arranges the three choices in two columns and caps the picker at `schema.WidthLG`.

::include[../../../go/examples/shop/docs/forms/builder/admin/picker.go#forms/builder/5]{meta='title="admin/categories.go"'}

[`Builder.BlockPickerWidth` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.BlockPickerWidth)

### Search input [#searchable]

`Searchable` lets users narrow the picker by typing part of a block's label.

[`Builder.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.Searchable)

## Headings

A heading starts with the block's position and its type's label. Choose what stays visible when a user scans a long page.

### Icons in headings [#block_icons]

`BlockIcons` repeats the picker's icons beside the headings. On this page the package icon marks the product cards.

[`Builder.BlockIcons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.BlockIcons)

### Headings without positions [#without_block_numbers]

`WithoutBlockNumbers` keeps the type labels and drops the positions.

[`Builder.WithoutBlockNumbers` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutBlockNumbers)

### Wrapped block headings [#without_block_label_truncation]

`WithoutBlockLabelTruncation` lets a whole heading wrap onto more lines.

[`Builder.WithoutBlockLabelTruncation` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutBlockLabelTruncation)

### Read-only block previews [#block_previews]

`BlockPreviews` shows each block's values as the View page does. The block's edit control opens its fields.

[`Builder.BlockPreviews` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.BlockPreviews)

## Adding, ordering and deleting

A user chooses a type before the form fills its defaults. Moving a block works as the [repeater's keyboard controls](repeater.md#ordering) do. A builder has no simple, grid or table layout and no extra item actions.

### Add-button label [#add_action_label]

`AddActionLabel` gives the category page its **Add a block** button.

[`Builder.AddActionLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.AddActionLabel)

### Add-button position [#add_action_alignment]

The button starts at `schema.AlignmentStart`. Pass `schema.AlignmentCenter` or `schema.AlignmentEnd` to `AddActionAlignment` to move it.

[`Builder.AddActionAlignment` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.AddActionAlignment)

### Insertion between items [#add_between]

`AddBetween` opens the picker between blocks as well as after the last one.

[`Builder.AddBetween` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.AddBetween)

### Minimum count [#min_items]

`MinItems` checks the number of blocks in a list that a request sends. Add `Required` when an empty page must fail too.

[`Builder.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.MinItems)

### Maximum count [#max_items]

`MaxItems` on the builder counts every type. At 20 blocks the example stops offering more, and a longer list that a request sends fails validation.

[`Builder.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.MaxItems)

### Copying items [#cloneable]

`Cloneable` inserts a copy right after the block.

[`Builder.Cloneable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.Cloneable)

### Folding items [#collapsible]

`Collapsible` lets a user fold an open block down to its heading.

[`Builder.Collapsible` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.Collapsible)

### Initially folded items [#collapsed]

`Collapsed` starts the blocks folded. An error opens the block that holds the invalid field.

[`Builder.Collapsed` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.Collapsed)

### Insertion controls [#without_adding]

`WithoutAdding` hides the controls that add a block. It shapes the control alone, so use `MaxItems` to bound what a request sends.

[`Builder.WithoutAdding` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutAdding)

### Removal controls [#without_deleting]

`WithoutDeleting` hides the delete buttons. Keep `MinItems` when the page needs a number of blocks.

[`Builder.WithoutDeleting` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutDeleting)

### Confirmation before removal [#requires_delete_confirmation]

`RequiresDeleteConfirmation` asks the user to confirm before the form removes a block.

[`Builder.RequiresDeleteConfirmation` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.RequiresDeleteConfirmation)

### Fixed insertion order [#without_reordering]

`WithoutReordering` hides the movement controls, so the blocks stay in the order they were added.

[`Builder.WithoutReordering` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutReordering)

### Movement buttons [#reorderable_with_buttons]

`ReorderableWithButtons` adds up and down buttons beside the drag handles.

[`Builder.ReorderableWithButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.ReorderableWithButtons)

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` defaults to 500 blocks. A save of a longer list returns `413` before any block is read, and so does the edit page of a record that holds more.

Laravel for Go has a [request limit](https://laravel.com/go/docs/0.x/routing#request-limits) of its own, which counts each member of each block. Raise `SERVER_MAX_INPUT_VARS` above its default of 1,000 when a page holds many blocks.

[`Builder.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` removes the cap. Keep a finite one when each request must bound the work that its blocks cost.

[`Builder.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Builder.WithoutMaxItemsForProcessing)

## Testing

This [test](../testing/forms.md) serves the category form with its page builder, puts a banner after a text block and leaves the banner's heading empty. The update answers `422` with the error at the second block's path, `page.1.data.heading`.

::include[../../../go/examples/shop/docs/forms/builder/tests/categories_test.go#forms/builder/6]{meta='title="tests/categories_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
