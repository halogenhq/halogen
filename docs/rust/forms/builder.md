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

In `CategoryResource`, bind `Builder` to `Category::page`. The team can combine a banner with an image, Markdown text and product cards. Limit the page to 20 blocks and the banner to one.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/builder.rs#forms/builder/1]{meta='title="src/admin/resources/categories.rs" preview="A category’s form ending in its page as three blocks, a banner with its heading and subheading, a Markdown text and a featured product, each headed by its icon and type."'}

Each variant of `PageBlock` wraps its own input struct. Derive `halogen::Input` on the structs and `halogen::Blocks` on the enum. The serde attributes put the snake-case variant name in `type` and its fields in `data`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/builder.rs#forms/builder/2]{meta='title="src/models/category.rs"'}

**Binds to:** `Json<Vec<PageBlock>>` or its nullable form, with an enum that implements the block contract.

**Compiles only on:** typed block lists. Each callback must build fields for its variant's input. A string column like `Category::name` can't hold blocks.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a builder can't write a column of type `String`
   |
   |     form.components((Builder::new(Category::name),))
   |                      ------------ ^^^^^^^^^^^^^^ this column isn't a JSON list of blocks
   |                      |
   |                      required by a bound introduced by this call
   |
   = help: the trait `BlockList` is not implemented for `String`
   = note: `Builder::new` takes a `Json<Vec<E>>` column, or an `Option` of one, of an enum `E` that derives `halogen::Blocks`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Block declarations](#block) | `block` | a `Block` and `FnOnce(Form<B>) -> Form<B>` | Register a type and its form. |
| [Block label](#blocklabel) | `Block::label` | `&'static str` | Name a type. |
| [Block icon](#blockicon) | `Block::icon` | `Icon` | Identify the type visually. |
| [Block group](#blockgroup) | `Block::group` | `&'static str` | Group picker choices. |
| [Per-type count](#blockmax_items) | `Block::max_items` | `u32` | Limit one type. |
| [Picker columns](#block_picker_columns) | `block_picker_columns` | columns | Arrange picker choices. |
| [Picker width](#block_picker_width) | `block_picker_width` | `Width` | Limit picker width. |
| [Search input](#searchable) | `searchable` | None | Filter the type list. |
| [Icons in headings](#block_icons) | `block_icons` | None | Repeat icons in headings. |
| [Headings without positions](#without_block_numbers) | `without_block_numbers` | None | Omit position numbers. |
| [Wrapped block headings](#without_block_label_truncation) | `without_block_label_truncation` | None | Wrap long headings. |
| [Read-only block previews](#block_previews) | `block_previews` | None | Show values until editing. |
| [Add-button label](#add_action_label) | `add_action_label` |  | Name the add button. |
| [Add-button position](#add_action_alignment) | `add_action_alignment` |  | Position the add button. |
| [Insertion between items](#add_between) | `add_between` | None | Insert between blocks. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require a minimum count. |
| [Maximum count](#max_items) | `max_items` | `u32` | Cap the whole page. |
| [Copying items](#cloneable) | `cloneable` | None | Duplicate a block. |
| [Folding items](#collapsible) | `collapsible` | None | Allow folding. |
| [Initially folded items](#collapsed) | `collapsed` | None | Start folded. |
| [Insertion controls](#without_adding) | `without_adding` | None | Hide add controls. |
| [Removal controls](#without_deleting) | `without_deleting` | None | Hide removal controls. |
| [Confirmation before removal](#requires_delete_confirmation) | `requires_delete_confirmation` | None | Confirm a removal. |
| [Fixed insertion order](#without_reordering) | `without_reordering` | None | Hide movement controls. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | None | Offer movement buttons. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bound per-request work. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Remove the processing limit. |

[Field basics](field-basics.md) covers placement. [Validation rules](validation-rules.md) lists count and child errors.

## Blocks

Each block evaluates expressions against its own data. A missing heading on the first banner produces `page.0.data.heading`. An undeclared type fails at `page.0`. Upload and option requests use the type in paths such as `page.product.product_id`.

### Block declarations [#block]

Pass the typed key and a closure to `Builder::block`. For example, `PageBlock::banner` gives the closure a `Form<BannerBlock>`. The [item form restrictions](repeater.md#schema) apply. Repeating a key stops boot.

```text
the `page` builder declares its `banner` block twice
```

[`block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block)

### Block label [#blocklabel]

`Block::label` names a type in the picker and the heading of each block of that type. It replaces the variant label.

[`Block::label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.label)

### Block icon [#blockicon]

`Block::icon` pairs the type with an icon in the picker. The example uses `Icon::Image` for the banner.

[`Block::icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.icon)

### Block group [#blockgroup]

`Block::group` puts related types under one heading. Ungrouped choices come first, then groups in declaration order.

[`Block::group` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.group)

### Per-type count [#blockmax_items]

`Block::max_items` limits one variant. After the first banner, the picker disables that choice. An extra banner submitted directly produces an error on `page`.

[`Block::max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.max_items)

## The picker

A builder with one type inserts it directly. With several types, **Add a block** opens the picker in registration order.

### Picker columns [#block_picker_columns]

`block_picker_columns` accepts fixed or responsive counts. A group stays together in one column.

[`block_picker_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_columns)

### Picker width [#block_picker_width]

This `Form<Category>` gives each block one field. It arranges the three choices in two columns and caps the picker at `Width::Large`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/builder.rs#forms/builder/5]{meta='title="src/admin/resources/products.rs"'}

[`block_picker_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_width)

### Search input [#searchable]

`searchable` lets users narrow the picker by typing part of a block label.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.searchable)

## Headings

Headings start with a position and the type's label. Choose what stays visible when a user scans a long page.

### Icons in headings [#block_icons]

`block_icons` repeats the picker icons beside the headings. On this page the package icon identifies product cards.

[`block_icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_icons)

### Headings without positions [#without_block_numbers]

`without_block_numbers` keeps the type labels while removing the positions.

[`without_block_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_numbers)

### Wrapped block headings [#without_block_label_truncation]

`without_block_label_truncation` lets the entire heading wrap onto additional lines.

[`without_block_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_label_truncation)

### Read-only block previews [#block_previews]

`block_previews` presents the block's values as on View. Open the edit control to change the fields.

[`block_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_previews)

## Adding, ordering and deleting

Users choose a type before the form can fill its defaults. Movement follows the [repeater keyboard controls](repeater.md#ordering). Builders support a list of blocks without simple, grid or table layouts or extra item actions.

### Add-button label [#add_action_label]

`add_action_label` gives the category page its **Add a block** button.

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_label)

### Add-button position [#add_action_alignment]

The button starts at `Alignment::Start`. Pass `Center` or `End` to `add_action_alignment` to reposition it.

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_alignment)

### Insertion between items [#add_between]

`add_between` opens the picker between existing blocks as well as after the last block.

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_between)

### Minimum count [#min_items]

`min_items` checks the number of blocks in a supplied list. Add `required` if an empty page must fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.min_items)

### Maximum count [#max_items]

`Builder::max_items` applies across all types. At 20 blocks the example stops offering additions. A longer submission fails validation.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items)

### Copying items [#cloneable]

`cloneable` inserts a copy immediately after the original block.

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.cloneable)

### Folding items [#collapsible]

`collapsible` lets a user fold an expanded block down to its heading.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsible)

### Initially folded items [#collapsed]

`collapsed` starts the blocks folded. A validation error opens the block that needs attention.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsed)

### Insertion controls [#without_adding]

`without_adding` removes insertion controls. Use a maximum count to limit submissions.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_adding)

### Removal controls [#without_deleting]

`without_deleting` hides the delete buttons. Keep a minimum count rule if the page needs a certain number of blocks.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_deleting)

### Confirmation before removal [#requires_delete_confirmation]

`requires_delete_confirmation` asks for confirmation before removing a block from the unsaved page.

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.requires_delete_confirmation)

### Fixed insertion order [#without_reordering]

`without_reordering` keeps blocks in insertion order by hiding movement controls.

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_reordering)

### Movement buttons [#reorderable_with_buttons]

`reorderable_with_buttons` offers up and down buttons alongside the drag handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.reorderable_with_buttons)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` limits the work of loading and saving a page. The default is 500 blocks. An oversized stored or submitted list returns `413` before block processing.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` lifts the cap. Keep a finite limit when requests need a bound on per-block work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_max_items_for_processing)

## Testing

Register the page builder on the category form. This [test](../testing/forms.md) puts a banner after a text block and leaves its heading empty. It expects `422` and checks the second block's path, `page.1.data.heading`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/builder.rs#forms/builder/6]{meta='title="tests/categories.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
