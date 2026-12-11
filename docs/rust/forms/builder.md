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

`Builder` edits a JSON list of typed blocks, each with its own input form.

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

**Binds to:** JSON lists of enums deriving `halogen::Blocks`, with nullable equivalents. Use `#[serde(tag = "type", content = "data")]`; each variant wraps a struct deriving `Input`, `Serialize` and `Deserialize`.

**Compiles only on:** typed block lists whose registered fields belong to the variant’s input. Values submit as `{ "type": "banner", "data": { ... } }`. Errors identify `page.0.data.heading`; an undeclared type fails at `page.0`.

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
| [Block declarations](#block) | `block` | a `Block` and `FnOnce(Form<B>) -> Form<B>` | Register a typed block key and a closure building its input form. |
| [Picker columns](#block_picker_columns) | `block_picker_columns` | columns | Arrange block types in fixed or responsive columns. |
| [Picker width](#block_picker_width) | `block_picker_width` | `Width` | Cap the picker’s width with `Width`. |
| [Search input](#searchable) | `searchable` | — | Add a search input that filters the choices by label. |
| [Icons in headings](#block_icons) | `block_icons` | — | Show the registered type icon beside each block’s heading label. |
| [Headings without positions](#without_block_numbers) | `without_block_numbers` | — | Omit the positional number from block headings and retain their type labels. |
| [Wrapped block headings](#without_block_label_truncation) | `without_block_label_truncation` | — | Wrap long block headings instead of cutting them to one line. |
| [Read-only block previews](#block_previews) | `block_previews` | — | Show each block’s values as View presents them and open its form through the edit control. |
| [Add-button label](#add_action_label) | `add_action_label` |  | Replace the text on the list’s add button with the supplied label. |
| [Add-button position](#add_action_alignment) | `add_action_alignment` |  | Place the add button at `Alignment::Start`, `Center` or `End`. |
| [Insertion between items](#add_between) | `add_between` | — | Offer insertion between adjacent items, as well as at the end. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require at least the configured item count when a value is supplied. |
| [Maximum count](#max_items) | `max_items` | `u32` | Reject a list above the configured count and stop the control offering further items once it reaches that count. |
| [Copying items](#cloneable) | `cloneable` | — | Add a copy control that inserts a duplicate immediately after its source. |
| [Folding items](#collapsible) | `collapsible` | — | Offer controls to fold expanded items to their headings. |
| [Initially folded items](#collapsed) | `collapsed` | — | Enable folding and start with item fields hidden. |
| [Insertion controls](#without_adding) | `without_adding` | — | Remove controls that add items. |
| [Removal controls](#without_deleting) | `without_deleting` | — | Remove deletion controls. |
| [Confirmation before removal](#requires_delete_confirmation) | `requires_delete_confirmation` | — | Ask the user to confirm before removing an item from the form. |
| [Fixed insertion order](#without_reordering) | `without_reordering` | — | Remove movement controls and retain insertion order. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | — | Add up and down buttons alongside the drag handles, providing another way to change list order. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap the number of values processed independently of the user-facing count rule. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Remove the processing-count cap. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Blocks

Each registered type has its own form and local expressions. Its typed enum key selects the input struct. Item-form restrictions follow [Repeater](repeater.md#schema); upload and option paths include the block type, such as `page.product.product_id`.

### Block declarations [#block]

Register a typed block key and a closure building its input form. Duplicate block types stop boot. Registration order determines picker order.

```text
the `page` builder declares its `banner` block twice
```

[`block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block)

### Block label [#blocklabel]

Name the type in the picker and block heading instead of using its enum variant’s label.

[`Block::label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.label)

### Block icon [#blockicon]

Place an icon beside the type’s picker label. Enable `block_icons` to repeat it in block headings.

[`Block::icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.icon)

### Block group [#blockgroup]

Place types under a picker heading. Ungrouped types appear first; groups follow their first declaration order.

[`Block::group` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.group)

### Per-type count [#blockmax_items]

Cap occurrences of one block type. The picker disables that type at its limit and the server rejects excess blocks on the list field.

[`Block::max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Block.html#method.max_items)

## The picker

Registration order controls the list of available types. A single type inserts directly; several types open a picker that can group and filter choices.

### Picker columns [#block_picker_columns]

Arrange block types in fixed or responsive columns. Each group stays together in one column.

[`block_picker_columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_picker_columns)

### Picker width [#block_picker_width]

Cap the picker’s width with `Width`. A single registered type inserts directly instead of opening a picker.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Search input [#searchable]

Add a search input that filters the choices by label. Relationship selects search their server-side source.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.searchable)

## Headings

Blocks start with a numbered type label. Choose whether to display icons, positions and wrapped headings.

### Icons in headings [#block_icons]

Show the registered type icon beside each block’s heading label.

[`block_icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_icons)

### Headings without positions [#without_block_numbers]

Omit the positional number from block headings and retain their type labels.

[`without_block_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_numbers)

### Wrapped block headings [#without_block_label_truncation]

Wrap long block headings instead of cutting them to one line.

[`without_block_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_block_label_truncation)

### Read-only block previews [#block_previews]

Show each block’s values as View presents them and open its form through the edit control.

[`block_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.block_previews)

## Adding, ordering and deleting

Movement uses the repeater’s drag and keyboard controls. Builders have no simple, grid or table mode and no extra item actions. The type must be selected before a block’s defaults can initialize its form.

### Add-button label [#add_action_label]

Replace the text on the list’s add button with the supplied label.

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_label)

### Add-button position [#add_action_alignment]

Place the add button at `Alignment::Start`, `Center` or `End`. It starts at Start.

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_action_alignment)

### Insertion between items [#add_between]

Offer insertion between adjacent items, as well as at the end. Repeater grids and tables keep insertion at the end.

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.add_between)

### Minimum count [#min_items]

Require at least the configured item count when a value is supplied. Add `required` when an empty selection must fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.min_items)

### Maximum count [#max_items]

Reject a list above the configured count and stop the control offering further items once it reaches that count.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items)

### Copying items [#cloneable]

Add a copy control that inserts a duplicate immediately after its source.

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.cloneable)

### Folding items [#collapsible]

Offer controls to fold expanded items to their headings.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsible)

### Initially folded items [#collapsed]

Enable folding and start with item fields hidden. Validation errors open the affected item.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.collapsed)

### Insertion controls [#without_adding]

Remove controls that add items. Use a maximum-count rule to constrain submitted values independently.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_adding)

### Removal controls [#without_deleting]

Remove deletion controls. This presentation option does not replace server count rules or field authorization.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_deleting)

### Confirmation before removal [#requires_delete_confirmation]

Ask the user to confirm before removing an item from the form.

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.requires_delete_confirmation)

### Fixed insertion order [#without_reordering]

Remove movement controls and retain insertion order.

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_reordering)

### Movement buttons [#reorderable_with_buttons]

Add up and down buttons alongside the drag handles, providing another way to change list order.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.reorderable_with_buttons)

### Processing limit [#max_items_for_processing]

`Builder::max_items_for_processing` caps stored and submitted lists separately from `max_items`. The default is 500; exceeding it returns `413` before block processing.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

Remove the processing-count cap. Set a finite cap when requests must bound their per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Builder.html#method.without_max_items_for_processing)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
