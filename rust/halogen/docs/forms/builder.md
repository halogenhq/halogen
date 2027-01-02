# Builder

Let your team build content from blocks, where each kind of block has its own fields.

## Introduction

A builder lets your team compose a list of blocks of different kinds. In this example, the page of a category is made of banners, texts and products. Call the `block` method for each kind, with the fields of that kind:

```rs title="src/admin/resources/categories.rs" preview="A Page field holding a banner block and a product block, each with its own fields."
use halogen::form::*;

use crate::models::{
    BannerBlock, Category, PageBlock, Product, ProductBlock, TextBlock,
};

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components([Builder::new(Category::page)
        .block(PageBlock::banner, banner_fields)
        .block(PageBlock::text, text_fields)
        .block(PageBlock::product, product_fields)])
}

pub fn banner_fields(banner: Form<BannerBlock>) -> Form<BannerBlock> {
    banner.components((
        TextInput::new(BannerBlock::heading).required(),
        TextInput::new(BannerBlock::subheading),
        FileUpload::new(BannerBlock::image).image().disk("public"),
    ))
}

pub fn text_fields(text: Form<TextBlock>) -> Form<TextBlock> {
    text.components([MarkdownEditor::new(TextBlock::content).required()])
}

pub fn product_fields(product: Form<ProductBlock>) -> Form<ProductBlock> {
    product.components((
        Select::relationship(ProductBlock::product_id, Product::name)
            .label("Product")
            .required(),
        TextInput::new(ProductBlock::note),
    ))
}
```

The button under the list opens a menu of the blocks, in the order of your code. If there is only one kind, the button adds it at once. The other examples on this page reuse these fields.

If every item has the same fields, use a [repeater](repeater.md). Like every field, a builder has methods for its [label, help and required mark](fields.md).

## Declaring the blocks

The column holds the blocks as JSON. Its type is `Json<Vec<PageBlock>>`, or an `Option` of it. Write a struct for each kind, then an enum that lists them and derives `halogen::Blocks`:

```rs title="src/models/category.rs"
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct BannerBlock {
    pub heading: String,
    #[serde(default)]
    pub subheading: Option<String>,
    /// The path of the banner's picture on the `public` disk.
    #[serde(default)]
    pub image: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct TextBlock {
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct ProductBlock {
    pub product_id: i64,
    #[serde(default)]
    pub note: Option<String>,
}

/// The blocks a category's page on the store is built from, in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum PageBlock {
    Banner(BannerBlock),
    Text(TextBlock),
    Product(ProductBlock),
}
```

The derive gives you a constant for each variant, named in snake case, such as `PageBlock::banner`. Pass it to `block`, with the function that returns its form.

Each block is saved with its type and its data, such as `{"type": "text", "data": {"content": "..."}}`. The type is the variant's name as Serde writes it. Your site reads the list and shows each type in its own way.

:::warning
Don't rename a type once you have saved blocks of it. A saved block whose type isn't in the builder shows no fields, and nobody can save the form until they delete the block.
:::

The fields of a block follow the [same rules](repeater.md#what-an-item-may-hold) as those of a repeater's items. If a field of the struct isn't in the form, it goes back to its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails.

## Arranging the fields

By default, the fields of a block are stacked. You may put them side by side using the `columns` method of the block's form:

```rs title="src/admin/resources/categories.rs" preview="A product block whose two fields sit side by side."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, |product| {
        product_fields(product).columns(2)
    }),
```

## Customizing the headings

### Changing the label and icon

By default, a block is named after its variant, so `TwoColumns` reads "Two columns". You may choose another name using the `label` method of the block, and give it an icon using `icon`:

```rs title="src/admin/resources/categories.rs" preview="Two blocks headed Featured product 1 and Text 2, each with an icon."
Builder::new(Category::page)
    .block(PageBlock::banner.icon(Icon::Image), banner_fields)
    .block(PageBlock::text.icon(Icon::Type), text_fields)
    .block(
        PageBlock::product
            .label("Featured product")
            .icon(Icon::Package),
        product_fields,
    )
    .block_icons(),
```

The icons always appear in the menu. To show them in the headings too, as here, call the `block_icons` method of the builder.

### Showing blocks as they read

If your team mostly reads the blocks, you may show their values rather than their forms using `block_previews`:

```rs title="src/admin/resources/categories.rs" preview="A text block and a product block shown as plain values, each with a pencil button."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .block_previews(),
```

The values look as they do on a View page, and the pencil opens the form of one block. If someone adds a block, or if a block has an error, its form is open at once.

## Customizing the menu

### Grouping the blocks

You may put the blocks under headings using the `group` method of each block:

```rs title="src/admin/resources/categories.rs" preview="An open menu with Banner and Text under Content, and Product under Catalog."
Builder::new(Category::page)
    .block(PageBlock::banner.group("Content"), banner_fields)
    .block(PageBlock::text.group("Content"), text_fields)
    .block(PageBlock::product.group("Catalog"), product_fields),
```

Blocks without a group come first.

### Searching the blocks

You may add a search box to the menu using `searchable`. It finds blocks by their labels:

```rs title="src/admin/resources/categories.rs" preview="An open menu with a search box above Banner, Text and Product."
Builder::new(Category::page)
    .block(PageBlock::banner, banner_fields)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .searchable(),
```

## Limiting the number of blocks

The `min_items` and `max_items` methods limit the whole list. To limit one kind, call the `max_items` method of its block. This page may have one banner:

```rs title="src/admin/resources/categories.rs" preview="An open menu where Banner is disabled, since the page already has one."
Builder::new(Category::page)
    .block(PageBlock::banner.max_items(1), banner_fields)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .min_items(1)
    .max_items(20),
```

Once a kind reaches its limit, the menu still shows it but your team can't choose it. If the list is full, or if every kind has reached its limit, the add button disappears.

Unlike a repeater, a builder starts empty even with a minimum.

By default, a list may hold 500 blocks when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. You may change this number using `max_items_for_processing`:

```rs title="src/admin/resources/categories.rs"
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .max_items_for_processing(1_000),
```

## Adding blocks

By default, the add button says "Add to" and the field's label. You may change this using `add_action_label`. The `add_between` method adds a button between every two blocks:

```rs title="src/admin/resources/categories.rs" preview="Two product blocks with a plus button between them and an Add a block button under them."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .add_action_label("Add a block")
    .add_between(),
```

## Moving, copying and deleting blocks

Your team may drag a block by its handle, press the buttons that move it up or down, or [move it from the keyboard](repeater.md#reordering-items). You may add more buttons to each block:

- `cloneable` adds a button that copies it. The copy appears right after the original.
- `requires_delete_confirmation` asks your team to confirm before a block is deleted.

This example uses both:

```rs title="src/admin/resources/categories.rs" preview="Two product blocks, each with buttons to move, copy and delete it."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .cloneable()
    .requires_delete_confirmation(),
```

You may also take buttons away. The `without_adding` method removes the add button, `without_deleting` the delete buttons and `without_reordering` everything that moves a block. To remove only the buttons beside the handle, use `without_reordering_buttons`. Your team may still edit what the blocks hold:

```rs title="src/admin/resources/categories.rs" preview="Two product blocks without any buttons."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .without_adding()
    .without_deleting()
    .without_reordering(),
```

These methods only change the form. The server still accepts a list with other blocks, or in another order.

## Folding the blocks

You may let your team fold the blocks using `collapsible`. To start with all of them folded, use `collapsed` alone:

```rs title="src/admin/resources/categories.rs" preview="Two folded blocks, Text 1 and Product 2."
Builder::new(Category::page)
    .block(PageBlock::text, text_fields)
    .block(PageBlock::product, product_fields)
    .collapsed(),
```

If there are two blocks or more, buttons above them fold and open all of them at once. A block opens by itself if one of its fields has an error.

## Available methods

A builder also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Builder | `Builder::new`, `block` | Edit blocks of different kinds. |
| Columns | `columns` on the block's form | Put the fields side by side. |
| Block label | `label`, `icon` on the block | Name a block and give it an icon. |
| Headings | `block_icons` | Show each block's icon in its heading. |
| Previews | `block_previews` | Show the values until someone edits them. |
| Groups | `group` on the block | Put blocks under a heading in the menu. |
| Search | `searchable` | Search the menu. |
| Count | `min_items`, `max_items` | Limit the list, or one kind of block. |
| Processing | `max_items_for_processing` | Limit the blocks that the server reads. |
| Add button | `add_action_label` | Change the button's text. |
| Insert | `add_between` | Add a block between two others. |
| Copy | `cloneable` | Copy a block. |
| Order | `without_reordering`, `without_reordering_buttons` | Keep the blocks in place, or move them by their handles alone. |
| Confirmation | `requires_delete_confirmation` | Ask before a block is deleted. |
| Fixed list | `without_adding`, `without_deleting` | Remove the add or delete buttons. |
| Folding | `collapsible`, `collapsed` | Fold the blocks. |
