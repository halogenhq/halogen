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

A builder lets your team compose a list of blocks of different kinds. In this example, the page of a category is made of banners, texts and products. :rust[Call the `block` method for each kind, with the fields of that kind]:go[Call the `Block` method for each kind, with the fields of that kind]:php[Pass each kind to the `blocks` method, with its name, its class and its fields]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-1]{meta='title="src/admin/resources/categories.rs" preview="A Page field holding a banner block and a product block, each with its own fields."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/resource.go#forms/repeater/builder-1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Forms/Builder/CategoryResource.php#forms/repeater/builder-1]{meta='title="app/Admin/CategoryResource.php"'}

The button under the list opens a menu of the blocks, in the order of your code. If there is only one kind, the button adds it at once. The other examples on this page reuse these fields.

If every item has the same fields, use a [repeater](repeater.md). Like every field, a builder has methods for its [label, help and required mark](fields.md).

## Declaring the blocks

:::rust
The column holds the blocks as JSON. Its type is `Json<Vec<PageBlock>>`, or an `Option` of it. Write a struct for each kind, then an enum that lists them and derives `halogen::Blocks`:
:::

:::go
The field holds the blocks as JSON. Its type is `db.JSON[[]PageBlock]`, or a pointer to it. Give each kind its own struct. In `PageBlock`, `Type` holds the name of the kind and `Data` holds its fields:
:::

:::php
The column holds the blocks as JSON, so cast it to `array` in your model. The class of each kind implements `Input`, and its constructor has a parameter for each field of the form:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/repeater/builder-2]{meta='title="models/category.go"'}

::include[../../php/examples/shop/docs/admin/Items/ProductBlock.php#forms/repeater/builder-2]{meta='title="app/Admin/Items/ProductBlock.php"'}

::include[../../php/examples/shop/docs/admin/Items/TextBlock.php#forms/repeater/builder-2]{meta='title="app/Admin/Items/TextBlock.php"'}

::include[../../php/examples/shop/docs/admin/Items/BannerBlock.php#forms/repeater/builder-2]{meta='title="app/Admin/Items/BannerBlock.php"'}

:::rust
The derive gives you a constant for each variant, named in snake case, such as `PageBlock::banner`. Pass it to `block`, with the function that returns its form.
:::

:::go
Pass the type and the function that returns its fields to `form.NewBuilderBlock`, then pass the result to `Block`.
:::

:::php
The first argument of `BuilderBlock::make` is the name of the type. A product block chooses its record with `Select::records`, since a block has no relationship.
:::

Each block is saved with its type and its data, such as `{"type": "text", "data": {"content": "..."}}`. :rust[The type is the variant's name as Serde writes it. ]Your site reads the list and shows each type in its own way.

:::warning
Don't rename a type once you have saved blocks of it. A saved block whose type isn't in the builder shows no fields, and nobody can save the form until they delete the block.
:::

The fields of a block follow the [same rules](repeater.md#what-an-item-may-hold) as those of a repeater's items. If a :rust[field of the struct]:go[field of the struct]:php[parameter of the class] isn't in the form, it goes back to :rust[its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails.]:go[its zero value.]:php[its default value.]

## Arranging the fields

By default, the fields of a block are stacked. You may put them side by side using the :rust[`columns`]:go[`Columns`]:php[`columns`] method :rust[of the block's form]:go[of the block]:php[of the block]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-columns]{meta='title="src/admin/resources/categories.rs" preview="A product block whose two fields sit side by side."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-columns]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-columns]{meta='title="app/Admin/CategoryResource.php"'}

## Customizing the headings

### Changing the label and icon

By default, a block is named after its :rust[variant, so `TwoColumns` reads "Two columns"]:go[type, so `banner` reads "Banner"]:php[type, so `banner` reads "Banner"]. You may choose another name using the :rust[`label`]:go[`Label`]:php[`label`] method of the block, and give it an icon using :rust[`icon`]:go[`Icon`]:php[`icon`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-labels]{meta='title="src/admin/resources/categories.rs" preview="Two blocks headed Featured product 1 and Text 2, each with an icon."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-labels]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-labels]{meta='title="app/Admin/CategoryResource.php"'}

The icons always appear in the menu. To show them in the headings too, as here, call the :rust[`block_icons`]:go[`BlockIcons`]:php[`blockIcons`] method of the builder.

### Showing blocks as they read

If your team mostly reads the blocks, you may show their values rather than their forms using :rust[`block_previews`]:go[`BlockPreviews`]:php[`blockPreviews`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-previews]{meta='title="src/admin/resources/categories.rs" preview="A text block and a product block shown as plain values, each with a pencil button."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-previews]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-previews]{meta='title="app/Admin/CategoryResource.php"'}

The values look as they do on a View page, and the pencil opens the form of one block. If someone adds a block, or if a block has an error, its form is open at once.

## Customizing the menu

### Grouping the blocks

You may put the blocks under headings using the :rust[`group`]:go[`Group`]:php[`group`] method of each block:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-groups]{meta='title="src/admin/resources/categories.rs" preview="An open menu with Banner and Text under Content, and Product under Catalog."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-groups]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-groups]{meta='title="app/Admin/CategoryResource.php"'}

Blocks without a group come first.

### Searching the blocks

You may add a search box to the menu using :rust[`searchable`]:go[`Searchable`]:php[`searchable`]. It finds blocks by their labels:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-searchable]{meta='title="src/admin/resources/categories.rs" preview="An open menu with a search box above Banner, Text and Product."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-searchable]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-searchable]{meta='title="app/Admin/CategoryResource.php"'}

## Limiting the number of blocks

The :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`]:php[`minItems` and `maxItems`] methods limit the whole list. To limit one kind, call the :rust[`max_items`]:go[`MaxItems`]:php[`maxItems`] method of its block. This page may have one banner:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-counts]{meta='title="src/admin/resources/categories.rs" preview="An open menu where Banner is disabled, since the page already has one."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-counts]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-counts]{meta='title="app/Admin/CategoryResource.php"'}

Once a kind reaches its limit, the menu still shows it but your team can't choose it. If the list is full, or if every kind has reached its limit, the add button disappears.

Unlike a repeater, a builder starts empty even with a minimum.

By default, a list may hold 500 blocks when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. You may change this number using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:php[`maxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-processing]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-processing]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-processing]{meta='title="app/Admin/CategoryResource.php"'}

## Adding blocks

By default, the add button says "Add to" and the field's label. You may change this using :rust[`add_action_label`]:go[`AddActionLabel`]:php[`addActionLabel`]. The :rust[`add_between`]:go[`AddBetween`]:php[`addBetween`] method adds a button between every two blocks:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-adding]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks with a plus button between them and an Add a block button under them."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-adding]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-adding]{meta='title="app/Admin/CategoryResource.php"'}

## Moving, copying and deleting blocks

Your team may drag a block by its handle, press the buttons that move it up or down, or [move it from the keyboard](repeater.md#reordering-items). You may add more buttons to each block:

- :rust[`cloneable`]:go[`Cloneable`]:php[`cloneable`] adds a button that copies it. The copy appears right after the original.
- :rust[`requires_delete_confirmation`]:go[`RequiresDeleteConfirmation`]:php[`requiresDeleteConfirmation`] asks your team to confirm before a block is deleted.

This example uses both:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-actions]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks, each with buttons to move, copy and delete it."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-actions]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-actions]{meta='title="app/Admin/CategoryResource.php"'}

You may also take buttons away. The :rust[`without_adding`]:go[`WithoutAdding`]:php[`withoutAdding`] method removes the add button, :rust[`without_deleting`]:go[`WithoutDeleting`]:php[`withoutDeleting`] the delete buttons and :rust[`without_reordering`]:go[`WithoutReordering`]:php[`withoutReordering`] everything that moves a block. To remove only the buttons beside the handle, use :rust[`without_reordering_buttons`]:go[`WithoutReorderingButtons`]:php[`withoutReorderingButtons`]. Your team may still edit what the blocks hold:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-fixed]{meta='title="src/admin/resources/categories.rs" preview="Two product blocks without any buttons."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-fixed]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-fixed]{meta='title="app/Admin/CategoryResource.php"'}

These methods only change the form. The server still accepts a list with other blocks, or in another order.

## Folding the blocks

You may let your team fold the blocks using :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`]. To start with all of them folded, use :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`] alone:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-collapsed]{meta='title="src/admin/resources/categories.rs" preview="Two folded blocks, Text 1 and Product 2."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-collapsed]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/builder.php#forms/repeater/builder-collapsed]{meta='title="app/Admin/CategoryResource.php"'}

A block opens by itself if one of its fields has an error.

## Available methods

A builder also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Builder | `Builder::new`, `block` | `NewBuilder`, `Block`, `NewBuilderBlock` | `Builder::make`, `blocks`, `BuilderBlock::make` | Edit blocks of different kinds. |
| Columns | `columns` on the block's form | `Columns` on the block | `columns` on the block | Put the fields side by side. |
| Block label | `label`, `icon` on the block | `Label`, `Icon` on the block | `label`, `icon` on the block | Name a block and give it an icon. |
| Headings | `block_icons` | `BlockIcons` | `blockIcons` | Show each block's icon in its heading. |
| Previews | `block_previews` | `BlockPreviews` | `blockPreviews` | Show the values until someone edits them. |
| Groups | `group` on the block | `Group` on the block | `group` on the block | Put blocks under a heading in the menu. |
| Search | `searchable` | `Searchable` | `searchable` | Search the menu. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | `minItems`, `maxItems` | Limit the list, or one kind of block. |
| Processing | `max_items_for_processing` | `MaxItemsForProcessing` | `maxItemsForProcessing` | Limit the blocks that the server reads. |
| Add button | `add_action_label` | `AddActionLabel` | `addActionLabel` | Change the button's text. |
| Insert | `add_between` | `AddBetween` | `addBetween` | Add a block between two others. |
| Copy | `cloneable` | `Cloneable` | `cloneable` | Copy a block. |
| Order | `without_reordering`, `without_reordering_buttons` | `WithoutReordering`, `WithoutReorderingButtons` | `withoutReordering`, `withoutReorderingButtons` | Keep the blocks in place, or move them by their handles alone. |
| Confirmation | `requires_delete_confirmation` | `RequiresDeleteConfirmation` | `requiresDeleteConfirmation` | Ask before a block is deleted. |
| Fixed list | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | `withoutAdding`, `withoutDeleting` | Remove the add or delete buttons. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | `collapsible`, `collapsed` | Fold the blocks. |
