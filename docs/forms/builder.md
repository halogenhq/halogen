---
title: Builder
description: Let your team build content from blocks, where each kind of block has its own fields.
type: reference
related:
  - forms/repeater
  - forms/rich-editor
  - forms/file-upload
  - forms/fields
filament: Builder
api:
  rust: halogen::form::Builder
  go: halogenhq.dev/halogen/form.Builder
---

## Introduction

A builder lets your team compose a list of blocks of different kinds. In this example, the page of a category is made of banners, texts and products. Call the :rust[`block`]:go[`Block`] method for each kind, with the fields of that kind:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-1]{meta='title="src/admin/resources/categories.rs" preview="A Page field holding a banner block and a product block, each with its own fields."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-1]{meta='title="admin/categories.go"'}

The button under the list opens a menu of the blocks, in the order that you declare them. If there is only one kind, the button adds it at once. The other examples on this page reuse these fields.

If every item has the same fields, use a [repeater](repeater.md). Like every field, a builder has methods for its [label, help and required mark](fields.md).

## Declaring the blocks

:::rust
The column holds the blocks as JSON, in a `Json<Vec<PageBlock>>` that may sit in an `Option`. Write a struct for each kind, then an enum that lists them and derives `halogen::Blocks`:
:::

:::go
The field holds the blocks as JSON, in a `db.JSON[[]PageBlock]` or a pointer to one. Give each kind its own struct. In `PageBlock`, `Type` holds the name of the kind and `Data` holds its fields:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/repeater/builder-2]{meta='title="models/category.go"'}

:::rust
The derive gives you a constant for each variant, named in snake case, such as `PageBlock::banner`. Pass it to `block`, with the function that returns its form.
:::

:::go
Pass the type and the function that returns its fields to `form.NewBuilderBlock`, then pass the result to `Block`.
:::

Each block is saved with its type and its data, such as `{"type": "text", "data": {"content": "..."}}`. :rust[The type is the variant's name as Serde writes it.] The type decides which fields a block shows and which rules check them. Your site reads the list and renders each type in its own way.

:::warning
Keep the names of the types once you have saved blocks. A stored block whose type isn't in the builder shows no fields, and the form can't be saved until someone deletes it.
:::

The fields of a block follow the [same rules](repeater.md#what-an-item-may-hold) as those of a repeater's items. If a field of the struct isn't in the form, it goes back to :rust[its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails.]:go[its zero value.]

## Arranging the fields

By default, the fields of a block stack. You may put them side by side using the :rust[`columns`]:go[`Columns`] method :rust[of the block's form]:go[of the block]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-columns]{meta='title="src/admin/resources/categories.rs" preview="A product block whose two fields sit side by side."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-columns]{meta='title="admin/categories.go"'}

## Customizing the headings

### Changing the label and icon

By default, a block is named after its :rust[variant, so `TwoColumns` reads "Two columns"]:go[type, so `banner` reads "Banner"]. You may change this using the :rust[`label`]:go[`Label`] method of the block, and give it an icon using :rust[`icon`]:go[`Icon`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-labels]{meta='title="src/admin/resources/categories.rs" preview="Two blocks headed Featured product 1 and Text 2, each with an icon."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-labels]{meta='title="admin/categories.go"'}

The menu shows the icons. The :rust[`block_icons`]:go[`BlockIcons`] method of the builder shows them in the headings too.

### Changing how the heading reads

Each heading ends with the position of the block, and a long label is cut off at the end of the line. You may remove the position using :rust[`without_block_numbers`]:go[`WithoutBlockNumbers`], and let the label take several lines using :rust[`without_block_label_truncation`]:go[`WithoutBlockLabelTruncation`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-numbers]{meta='title="src/admin/resources/categories.rs" preview="A block headed Product that the team recommends, without a number."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-numbers]{meta='title="admin/categories.go"'}

### Showing blocks as they read

If your team mostly reads the blocks, you may show their values rather than their forms using :rust[`block_previews`]:go[`BlockPreviews`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-previews]{meta='title="src/admin/resources/categories.rs" preview="A text block and a product block shown as plain values, each with a pencil button."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-previews]{meta='title="admin/categories.go"'}

The values look as they do on a View page. The pencil opens the form of one block. A block that was just added, or that has an error, shows its form at once.

## Customizing the menu

### Using several columns

If you have many blocks, you may show them in columns using :rust[`block_picker_columns`]:go[`BlockPickerColumns`] and widen the menu using :rust[`block_picker_width`]:go[`BlockPickerWidth`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-5]{meta='title="src/admin/resources/categories.rs" preview="An open menu offering Banner, Text and Product in two columns."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-5]{meta='title="admin/categories.go"'}

### Grouping the blocks

You may put the blocks under headings using the :rust[`group`]:go[`Group`] method of each block:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-groups]{meta='title="src/admin/resources/categories.rs" preview="An open menu with Banner and Text under Content, and Product under Catalog."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-groups]{meta='title="admin/categories.go"'}

Blocks without a group come first.

### Searching the blocks

You may add a search box to the menu using :rust[`searchable`]:go[`Searchable`]. It finds blocks by their labels:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-searchable]{meta='title="src/admin/resources/categories.rs" preview="An open menu with a search box above Banner, Text and Product."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-searchable]{meta='title="admin/categories.go"'}

## Limiting the number of blocks

The :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`] methods limit the whole list. A block has its own :rust[`max_items`]:go[`MaxItems`], such as one banner for each page:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-counts]{meta='title="src/admin/resources/categories.rs" preview="An open menu where Banner is disabled, since the page already has one."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-counts]{meta='title="admin/categories.go"'}

Once a kind reaches its limit, the menu shows it but your team can't choose it. If the list is full, or every kind has reached its limit, the add button disappears.

Unlike a repeater, a builder starts empty even with a minimum.

By default, a list may hold 500 blocks when a record is opened or saved. With more, the server answers with a 413 error before it checks them. You may change this limit using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-processing]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-processing]{meta='title="admin/categories.go"'}

To remove the limit, call :rust[`without_max_items_for_processing`]:go[`WithoutMaxItemsForProcessing`].

## Adding blocks

You may change the text of the add button using :rust[`add_action_label`]:go[`AddActionLabel`] and its place using :rust[`add_action_alignment`]:go[`AddActionAlignment`]. The :rust[`add_between`]:go[`AddBetween`] method adds a button between every two blocks:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-adding]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks with a plus button between them and a centered Add a block button."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-adding]{meta='title="admin/categories.go"'}

By default, the button says "Add to" and the field's label, and sits at the start of the line.

## Moving, copying and deleting blocks

Your team may drag a block by its handle, or [move it from the keyboard](repeater.md#reordering-items). The :rust[`reorderable_with_buttons`]:go[`ReorderableWithButtons`] method adds buttons that move a block up or down. The :rust[`cloneable`]:go[`Cloneable`] method adds one that copies it, and :rust[`requires_delete_confirmation`]:go[`RequiresDeleteConfirmation`] asks before a block is deleted:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-actions]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks, each with buttons to move, copy and delete it."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-actions]{meta='title="admin/categories.go"'}

The copy appears right after the original.

To keep the list as it is, remove the add button using :rust[`without_adding`]:go[`WithoutAdding`], the delete buttons using :rust[`without_deleting`]:go[`WithoutDeleting`] and the handles using :rust[`without_reordering`]:go[`WithoutReordering`]. Your team may still edit what the blocks hold:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-fixed]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks without any buttons."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-fixed]{meta='title="admin/categories.go"'}

## Folding the blocks

You may let your team fold the blocks using :rust[`collapsible`]:go[`Collapsible`]. To start with all of them folded, use :rust[`collapsed`]:go[`Collapsed`] alone:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-collapsed]{meta='title="src/admin/resources/categories.rs" preview="Two folded blocks, Text 1 and Product 2."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-collapsed]{meta='title="admin/categories.go"'}

A block opens by itself if one of its fields has an error.

## Available methods

A builder also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Builder | `Builder::new`, `block` | `NewBuilder`, `Block`, `NewBuilderBlock` | Edit blocks of different kinds. |
| Columns | `columns` on the block's form | `Columns` on the block | Put the fields side by side. |
| Block label | `label`, `icon` on the block | `Label`, `Icon` on the block | Name a block and give it an icon. |
| Headings | `block_icons`, `without_block_numbers`, `without_block_label_truncation` | `BlockIcons`, `WithoutBlockNumbers`, `WithoutBlockLabelTruncation` | Change what a heading shows. |
| Previews | `block_previews` | `BlockPreviews` | Show the values until someone edits them. |
| Menu | `block_picker_columns`, `block_picker_width` | `BlockPickerColumns`, `BlockPickerWidth` | Set the menu's columns and width. |
| Groups | `group` on the block | `Group` on the block | Put blocks under a heading in the menu. |
| Search | `searchable` | `Searchable` | Search the menu. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Limit the list, or one kind of block. |
| Processing | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Limit the blocks that the server reads. |
| Add button | `add_action_label`, `add_action_alignment` | `AddActionLabel`, `AddActionAlignment` | Change the button's text and place. |
| Insert | `add_between` | `AddBetween` | Add a block between two others. |
| Copy | `cloneable` | `Cloneable` | Copy a block. |
| Order | `reorderable_with_buttons`, `without_reordering` | `ReorderableWithButtons`, `WithoutReordering` | Add buttons to move blocks, or keep them in place. |
| Confirmation | `requires_delete_confirmation` | `RequiresDeleteConfirmation` | Ask before a block is deleted. |
| Fixed list | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | Remove the add or delete buttons. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | Fold the blocks. |
