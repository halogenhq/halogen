---
title: Builder
description: A list of blocks of several types, each with a form of its own, kept in a JSON column as an enum of blocks.
type: reference
related:
  - forms/repeater
  - forms/rich-editor
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: Builder
preview: A category's form ending in its page as three blocks, a banner with its heading and subheading, a Markdown text and a featured product, each headed by its icon and type.
---

`Builder` is a field that composes a list from blocks of several types, each filled in through the form of its type.

![A category's page in the builder: a banner block with its heading and picture, a text block, and the picker open on Banner, Text and Product](/previews/forms/builder.png)

## Usage

Each category has a page on the store, which the team builds from a banner, passages of text and cards of chosen products:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{
    Builder, FileUpload, Form, MarkdownEditor, Select, TextInput, Textarea,
};
use halogen::table::{Table, TextColumn};

use crate::models::{
    BannerBlock, Category, CategoryPolicy, PageBlock, Product, ProductBlock, TextBlock,
};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug).required().unique(),
            Builder::new(Category::page)
                // A page opens with one banner at most.
                .block(PageBlock::banner.icon(Icon::Image).max_items(1), |banner| {
                    banner.components((
                        TextInput::new(BannerBlock::heading).required().max_length(80),
                        Textarea::new(BannerBlock::subheading).rows(2).max_length(200),
                        FileUpload::new(BannerBlock::image)
                            .image()
                            .disk("public")
                            .directory("categories"),
                    ))
                })
                .block(PageBlock::text.icon(Icon::Type), |text| {
                    text.components((MarkdownEditor::new(TextBlock::content)
                        .hidden_label()
                        .required(),))
                })
                .block(PageBlock::product.icon(Icon::Package), |card| {
                    card.components((
                        Select::relationship(ProductBlock::product_id, Product::name)
                            .label("Product")
                            .searchable()
                            .required(),
                        TextInput::new(ProductBlock::note).max_length(80),
                    ))
                })
                .block_icons()
                .add_action_label("Add a block")
                .add_between()
                .max_items(20)
                .collapsible()
                .column_span_full(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).searchable(),))
    }
}
# fn main() {}
```

The blocks are the variants of an enum that derives `halogen::Blocks` with `#[serde(tag = "type", content = "data")]`, each holding a struct that derives `halogen::Input`. The derive gives each variant a typed key, such as `PageBlock::banner`, which `block` takes:

```rust,standalone_crate {title="src/models/category.rs"}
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
# fn main() {}
```

The browser sends the blocks as a JSON array of `{ "type": "banner", "data": { .. } }` objects, as serde reads an adjacently tagged enum, and the field starts without any block. The server validates each block's `data` by its type's form, with the block's own values in its conditions, and reports its errors under a path such as `page.0.data.heading`. A block of a type the builder doesn't declare fails as `page.0`.

A block's form is an item form, with everything that a [repeater's items](repeater.md#schema) take. Its fields' paths carry the block's type, as `page.product.product_id` does, so a file field uploads for its own type of block and a relationship select's options come from `{panel}/{resource}/fields/page.product.product_id/options`.

**Binds to:** `Json<Vec<E>>`, or an `Option` of one, of an enum `E` that derives `halogen::Blocks`.

**Compiles only on those columns.**

<details>
<summary><code>Builder</code> on a <code>String</code> column</summary>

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

| Method | Takes | Does |
|---|---|---|
| [`block`](#block) | a `Block` and `FnOnce(Form<B>) -> Form<B>` | Declares a type of block and its form |
| [`block_picker_columns`](#block_picker_columns) | columns | Lays the picker out in columns |
| [`block_picker_width`](#block_picker_width) | `Width` | Lets the picker grow that wide |
| [`searchable`](#searchable) | | Filters the picker by label |
| [`block_icons`](#block_icons) | | Shows each block's icon in its heading |
| [`without_block_numbers`](#without_block_numbers) | | Leaves positions out of the headings |
| [`without_block_label_truncation`](#without_block_label_truncation) | | Wraps a long heading |
| [`block_previews`](#block_previews) | | Shows each block's values rather than its form |
| [`add_action_label`](#add_action_label), [`add_action_alignment`](#add_action_alignment), [`add_between`](#add_between) | | Words and places the add buttons |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many blocks the list holds |
| [`cloneable`](#cloneable), [`collapsible`](#collapsible), [`collapsed`](#collapsed) | | Copies and folds blocks |
| [`without_adding`](#without_adding), [`without_deleting`](#without_deleting), [`requires_delete_confirmation`](#requires_delete_confirmation) | | Shapes adding and deleting |
| [`without_reordering`](#without_reordering), [`reorderable_with_buttons`](#reorderable_with_buttons) | | Changes how blocks move |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps how many blocks a request may carry |

`Builder` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## Blocks

### `block`

Declares a type of block, with the form that its blocks fill, built from an empty form of one column. The form takes only the fields of that variant's struct, so a field of another block's struct fails to compile. Declaring a type twice fails the boot:

```text
the `page` builder declares its `banner` block twice
```

The picker offers the types in the order the builder declares them, and a builder of one type adds its block without a picker. A `Block` takes options of its own:

| `Block` method | Does |
|---|---|
| `label("Hero")` | Names the type in the picker and on its blocks, rather than the variant's label |
| `icon(Icon::Image)` | Shows an icon beside the label in the picker, and with [`block_icons`](#block_icons) in each heading |
| `group("Media")` | Files the type under a heading of the picker, after the types of no group |
| `max_items(1)` | Takes that many blocks of the type at most: the picker stops offering it, and a save with more fails on the list with "The page field holds at most 1 Banner block." |

[`Builder::block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block)

## The picker

The user adds a block from a picker under the list or, with [`add_between`](#add_between), between two blocks.

### `block_picker_columns`

Lays the picker's types out in as many of these columns as keep 14 rem each in the picker, or in a `Responsive` count of them. Each group stays whole in one column.

### `block_picker_width`

Lets the picker grow as wide as a `Width`, for its columns.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Category, PageBlock, TextBlock};
# fn form(form: Form<Category>) -> Form<Category> { form.components((
Builder::new(Category::page)
    .block(PageBlock::text, |text| {
        text.components((MarkdownEditor::new(TextBlock::content).required(),))
    })
    .block_picker_columns(2)
    .block_picker_width(Width::Large)
# ,)) }
# fn main() {}
```

### `searchable`

Filters the picker's types by label as the user types, in the browser, for a builder of many types.

## Headings

Each block shows under a heading of its position and its type's label, as "2. Text".

### `block_icons`

Shows each block's icon in its heading, beside its type's label.

### `without_block_numbers`

Leaves each block's position out of its heading.

### `without_block_label_truncation`

Wraps a long heading rather than cutting it to one line.

### `block_previews`

Shows each block's values as a View page would, with a button that opens its form, so a long list reads as the page it makes.

## Adding, ordering and deleting

A builder adds, moves and deletes its blocks as a [`Repeater`](repeater.md) does its items, with the same handle and keys. It has no table, grid or simple mode, and its blocks take no extra item actions, since each type has a struct of its own. A form without a value starts with no block, since only the user can choose a block's type.

### `add_action_label`

Words the button that adds a block, rather than "Add to" and the field's label.

### `add_action_alignment`

Places that button at `Alignment::Center` or `Alignment::End`, rather than at the start of the row.

### `add_between`

Offers the picker between each two blocks, so a block goes where it belongs.

### `min_items`

Requires at least that many blocks, with the `min_items` rule.

### `max_items`

Allows at most that many blocks, with the `max_items` rule. The picker stops offering blocks at the maximum.

### `cloneable`

Adds a button that copies a block right after it.

### `collapsible`

Lets the user fold each block down to its heading.

### `collapsed`

Makes the blocks collapsible and starts them folded. A folded block unfolds when one of its fields has an error.

### `without_adding`

Leaves out the buttons that add blocks. `max_items` still validates what a save submits.

### `without_deleting`

Leaves out the buttons that delete blocks. `min_items` still validates what a save submits.

### `requires_delete_confirmation`

Asks the user to confirm before a block goes.

### `without_reordering`

Keeps the blocks in the order they were added.

### `reorderable_with_buttons`

Adds buttons beside each block's handle that move it up and down.

### `max_items_for_processing`

A builder processes 500 blocks at most. A save that submits more, or an edit page that loads more, fails with a `413` before any block is validated. `max_items_for_processing(n)` sets another limit.

### `without_max_items_for_processing`

Processes every block, however many.

## Testing

Send the blocks as values of the enum with [`FormData`](../testing/forms.md). A block's error carries its position and `data`:

```rust,no_run,test_harness {title="tests/categories.rs"}
use app::admin::resources::CategoryResource;
use app::models::{BannerBlock, Category, PageBlock, TextBlock, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_banner_needs_a_heading(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let page = vec![
        PageBlock::Text(TextBlock { content: "Sound for every room.".to_owned() }),
        PageBlock::Banner(BannerBlock {
            heading: String::new(),
            subheading: None,
            image: None,
        }),
    ];

    app.halogen()
        .update::<CategoryResource>(
            category.id,
            FormData::new().set(Category::page, Some(Json(page))),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["page.1.data.heading"]);
    Ok(())
}
```

## See also

- Reference: [`Repeater`](repeater.md), for items of one shape
- Reference: [`RichEditor`](rich-editor.md), whose custom blocks sit inside formatted text
- Reference: [`FileUpload`](file-upload.md), which uploads inside blocks
- Testing: [Test forms](../testing/forms.md)
- [`Builder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html)
