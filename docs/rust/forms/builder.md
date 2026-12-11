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
---

`Builder` edits a list of blocks whose types each declare their own typed form.

## Usage

```rust,standalone_crate {title="src/admin/resources/categories.rs" preview="A category's form ending in its page as three blocks, a banner with its heading and subheading, a Markdown text and a featured product, each headed by its icon and type."}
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

Declare the stored shapes with `halogen::Blocks` on an enum tagged by `#[serde(tag = "type", content = "data")]`. Each variant wraps a struct deriving `Input`. The derive supplies typed block keys such as `PageBlock::banner`:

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

The form starts empty on Create. The browser submits an array of objects shaped like `{ "type": "banner", "data": { .. } }`. Each block's form validates its `data`, and local expressions read that block's values. Errors name the block and field, such as `page.0.data.heading`; an undeclared type fails at `page.0`.

Block forms obey [repeater item rules](repeater.md#schema). Paths for uploads and relationship options include the type, such as `page.product.product_id`, so the server can resolve the declared field.

**Binds to:** `Json<Vec<E>>` or its nullable equivalent, where `E` derives `Blocks`.

**Compiles only on:** typed block lists.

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

Labels, placement and access use the shared [field options](field-basics.md). The shared [validation rules](validation.md) also apply.

## Blocks



### `block`

`Builder::block` registers a typed block key and builds its fields from an empty one-column form. Fields must belong to the variant's input struct. Declaring the same type twice stops boot:

```text
the `page` builder declares its `banner` block twice
```

[`block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block)

The picker follows registration order. If only one type is registered, adding a block skips the picker. Configure each typed `Block` with these methods:

| `Block` method | Does |
|---|---|
| `label("Hero")` | Names the type in the picker and on its blocks, rather than the variant's label |
| `icon(Icon::Image)` | Shows an icon beside the label in the picker, and with [`block_icons`](#block_icons) in each heading |
| `group("Media")` | Files the type under a heading of the picker, after the types of no group |
| `max_items(1)` | Takes that many blocks of the type at most: the picker stops offering it, and a save with more fails on the list with "The page field holds at most 1 Banner block." |

### `Block::label`

`Block::label` supplies the name used in the picker and block headings instead of the variant label.

[`Block::label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.label)

### `Block::icon`

`Block::icon` sets the icon in the picker. `block_icons` also displays it in each block heading.

[`Block::icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.icon)

### `Block::group`

`Block::group` places types under a picker heading. Ungrouped types come first; groups follow their first declaration order.

[`Block::group` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.group)

### `Block::max_items`

`Block::max_items` restricts the count of one type. The picker disables that type at the limit, and server validation rejects an excess on the list. For a single banner the error is “The page field holds at most 1 Banner block.”

[`Block::max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.max_items)

## The picker



### `block_picker_columns`

`block_picker_columns` lays out the picker with numeric or responsive columns. Numeric columns retain a 14 rem minimum; each group stays in one column.

[`block_picker_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_columns)

### `block_picker_width`

`block_picker_width` caps the picker at a `Width`. Register several types so the add button opens a picker rather than inserting the only type directly. Open **Add a block** to choose among the types in two columns.

```rust,standalone_crate
# use app::*;
use crate::models::{BannerBlock, Category, PageBlock, Product, ProductBlock, TextBlock};
use halogen::form::*;
fn form(form: Form<Category>) -> Form<Category> {
    form.components((Builder::new(Category::page)
        .block(PageBlock::banner, |banner| {
            banner.components((TextInput::new(BannerBlock::heading).required(),))
        })
        .block(PageBlock::text, |text| {
            text.components((MarkdownEditor::new(TextBlock::content).required(),))
        })
        .block(PageBlock::product, |product| {
            product.components((Select::relationship(
                ProductBlock::product_id,
                Product::name,
            ),))
        })
        .add_action_label("Add a block")
        .block_picker_columns(2)
        .block_picker_width(Width::Large),))
}
# fn main() {}
```

[`block_picker_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_width)

### `searchable`

`searchable` adds a search field that filters the picker’s labels in the browser.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.searchable)

## Headings

A block heading contains its position and type by default, for example **2. Text**.

### `block_icons`

`block_icons` includes each registered type’s icon in its block headings.

[`block_icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_icons)

### `without_block_numbers`

`without_block_numbers` displays the type label without a position number.

[`without_block_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_numbers)

### `without_block_label_truncation`

`without_block_label_truncation` allows headings to wrap across lines.

[`without_block_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_label_truncation)

### `block_previews`

`block_previews` shows read-only block values and gives each block an edit control that opens its form.

[`block_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_previews)

## Adding, ordering and deleting

Blocks use [`Repeater`](repeater.md) movement controls and keyboard behavior. A builder has no simple, table or grid mode and accepts no extra item actions. A block can be initialized only after its type is chosen.

### `add_action_label`

`add_action_label` supplies the text on the add button.

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_label)

### `add_action_alignment`

`add_action_alignment` places the add button at `Alignment::Center` or `End`. It starts at `Start`.

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_alignment)

### `add_between`

`add_between` supplies insertion pickers between blocks as well as at the end.

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_between)

### `min_items`

`min_items` enforces a minimum total count during server validation.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.min_items)

### `max_items`

`max_items` enforces the total count and prevents the picker adding beyond it.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items)

### `cloneable`

`cloneable` gives each block a control that copies it immediately after the original.

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.cloneable)

### `collapsible`

`collapsible` gives each expanded block a control for folding it to its heading.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsible)

### `collapsed`

`collapsed` enables folding and hides block fields initially. A validation error opens its block.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsed)

### `without_adding`

`without_adding` removes insertion controls. `max_items` still validates submitted counts.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_adding)

### `without_deleting`

`without_deleting` removes delete controls. `min_items` still validates submitted counts.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_deleting)

### `requires_delete_confirmation`

`requires_delete_confirmation` opens a confirmation before a block is removed.

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.requires_delete_confirmation)

### `without_reordering`

`without_reordering` removes movement controls and retains insertion order.

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_reordering)

### `reorderable_with_buttons`

`reorderable_with_buttons` adds up/down controls beside the drag handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.reorderable_with_buttons)

### `max_items_for_processing`

`max_items_for_processing` changes the default processing cap of 500 blocks. A stored list or submission beyond it returns `413` before block processing.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items_for_processing)

### `without_max_items_for_processing`

`without_max_items_for_processing` removes the processing-count cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_max_items_for_processing)

## Testing

Use typed enum values with [`FormData`](../testing/forms.md). A required field inside a block reports an indexed path under `data`:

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
