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

`Builder` composes an ordered list of typed blocks, with a different form for each block type.

![A category's page in the builder: a banner block with its heading and picture, a text block, and the picker open on Banner, Text and Product](/previews/forms/builder.png)

## Usage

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

Derive `halogen::Blocks` on an adjacently tagged enum using `#[serde(tag = "type", content = "data")]`. Each variant holds a struct deriving `Input`; the derive creates typed keys such as `PageBlock::banner`:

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

The browser submits `{ "type": "banner", "data": { .. } }` objects in an array. Create starts empty. Each block validates through its declared form and local conditions. Errors use paths such as `page.0.data.heading`; an undeclared block type fails at `page.0`.

Block forms follow [repeater item rules](repeater.md#schema). Upload and option paths include the block type, for example `page.product.product_id`, allowing the server to select the correct field configuration.

**Binds to:** `Json<Vec<E>>` and its `Option` equivalent, where `E` derives `Blocks`.

**Compiles only on:** typed block lists.

<details>
<summary>A builder bound to a text column</summary>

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

`Builder` also takes every [field option](field-basics.md) and shared [validation rule](validation.md).

## Blocks

### `block`

Registers a block type and builds its form from an empty one-column form. Fields must belong to the variant's input struct. Registering a type twice stops boot:

```text
the `page` builder declares its `banner` block twice
```

Types appear in registration order; a single type can be added without opening a picker. Each typed `Block` supports these options:

| `Block` method | Does |
|---|---|
| `label("Hero")` | Names the type in the picker and on its blocks, rather than the variant's label |
| `icon(Icon::Image)` | Shows an icon beside the label in the picker, and with [`block_icons`](#block_icons) in each heading |
| `group("Media")` | Files the type under a heading of the picker, after the types of no group |
| `max_items(1)` | Takes that many blocks of the type at most: the picker stops offering it, and a save with more fails on the list with "The page field holds at most 1 Banner block." |

[`Builder::block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block)

### `Block::label`

Overrides the type name in the picker and block headings.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.label)

### `Block::icon`

Adds a picker icon, also displayed in headings when `block_icons` is enabled.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.icon)

### `Block::group`

Places a type beneath a picker heading. Ungrouped types appear first; groups follow their first declaration order.

[`group` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.group)

### `Block::max_items`

Limits blocks of this type in both the picker and server validation. An excess fails on the list, such as "The page field holds at most 1 Banner block."

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.max_items)

## The picker

### `block_picker_columns`

Arranges available types in numeric or responsive columns. Numeric counts use the 14 rem minimum; groups remain together in one column.

[`block_picker_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_columns)

### `block_picker_width`

Sets the picker's maximum `Width` to accommodate its columns.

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

[`block_picker_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_width)

### `searchable`

Filters available types by label in the browser.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.searchable)

## Headings

Headings default to position and type, such as **2. Text**.

### `block_icons`

Displays each type's icon beside its heading.

[`block_icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_icons)

### `without_block_numbers`

Omits the position from headings.

[`without_block_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_numbers)

### `without_block_label_truncation`

Wraps long headings across lines.

[`without_block_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_label_truncation)

### `block_previews`

Displays block values read-only with an edit control that opens their form.

[`block_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_previews)

## Adding, ordering and deleting

Blocks share [`Repeater`](repeater.md) movement controls and keyboard behavior. Builder has no table, grid or simple mode and no extra item actions. It cannot initialize a block until the user chooses its type.

### `add_action_label`

Overrides the default add-button text.

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_label)

### `add_action_alignment`

Places the button at `Alignment::Center` or `End` instead of the row start.

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_alignment)

### `add_between`

Offers insertion pickers between blocks as well as below the list.

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_between)

### `min_items`

Requires a minimum block count.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.min_items)

### `max_items`

Sets the maximum in validation and stops the picker offering more blocks at the limit.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items)

### `cloneable`

Adds a control to copy a block after itself.

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.cloneable)

### `collapsible`

Allows blocks to fold to their headings, starting expanded.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsible)

### `collapsed`

Starts collapsible blocks folded. Field errors reopen affected blocks.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsed)

### `without_adding`

Hides add controls. `max_items` still checks submitted counts.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_adding)

### `without_deleting`

Hides removal controls. `min_items` still checks submitted counts.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_deleting)

### `requires_delete_confirmation`

Asks before removing a block.

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.requires_delete_confirmation)

### `without_reordering`

Removes movement controls and retains insertion order.

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_reordering)

### `reorderable_with_buttons`

Adds up/down buttons beside drag handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.reorderable_with_buttons)

### `max_items_for_processing`

Sets the processing cap, which defaults to 500. Oversized submissions and stored lists return `413` before processing blocks.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes that processing cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_max_items_for_processing)

## Testing

Submit enum values with [`FormData`](../testing/forms.md) and assert indexed errors beneath `data`:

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
