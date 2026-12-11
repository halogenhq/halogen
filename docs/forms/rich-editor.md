---
title: RichEditor
description: Edit formatted HTML or JSON with a TipTap editor, server sanitation, images, custom blocks, mentions, merge tags and shared drafts.
type: reference
related:
  - forms/markdown-editor
  - forms/file-upload
  - realtime-and-collaboration/collaborative-editing
  - forms/field-basics
prerequisites:
  - forms
filament: RichEditor
---

`RichEditor` lets the user format content and saves it as HTML or a TipTap JSON document.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form ending in a rich text description, with bold text and a bulleted list under the editor's toolbar."}
# use app::*;
use halogen::form::{Form, Money, RichEditor, RichEditorTool, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        use RichEditorTool::*;

        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug).required().unique(),
            TextInput::new(Product::sku).required().max_length(32).unique(),
            TextInput::new(Product::price).required().mask(Money {
                thousands: ',',
                decimal: '.',
                precision: 2,
            }),
            Select::relationship(Product::category_id, Category::name).required(),
            RichEditor::new(Product::description)
                .toolbar_buttons(&[
                    &[Bold, Italic, Link],
                    &[H2, H3, BulletList, OrderedList],
                    &[Undo, Redo],
                ])
                .column_span_full(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The column determines storage: text receives HTML, and JSON receives the document. Clearing writes `null` to nullable or JSON columns and `""` to non-nullable text. The renderer loads the editor's separate chunk on first use.

**Binds to:** text columns of type `String` and JSON columns of type `serde_json::Value`, including their `Option` variants.

**Compiles only on:** the supported text or JSON column types.

<details>
<summary>A rich editor bound to a decimal column</summary>

```text
error[E0277]: a rich editor can't write a column of type `laravel::numeric::Decimal`
   |
   |     form.components((RichEditor::new(Product::price),))
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column holds neither HTML nor a JSON document
   |
   = help: the trait `RichContent` is not implemented for `laravel::numeric::Decimal`
   = note: `RichEditor` takes a `String` column, which it writes HTML into, or a `serde_json::Value` column, which it writes TipTap's JSON document into, or an `Option` of one
```

</details>

### What a save keeps

Every submission passes through the server's allow-list sanitizer. It keeps supported formatting, layout attributes and safe links while removing scripts, event handlers and `javascript:` URLs. JSON documents may nest at most 100 levels.

Configure accepted content through [protocols](#link_protocols), [plugins](#plugin), [custom blocks](#custom_block), [mentions](#mentions) and [merge tags](#merge_tags). Display stored content with [`rich_content::render`](#rich_contentrender) and matching sanitation rules.

## Options

| Method | Takes | Does |
|---|---|---|
| [`toolbar_buttons`](#toolbar_buttons) | groups of `RichEditorTool` or `ToolbarItem` | Sets the toolbar's buttons and dropdowns |
| [`disable_toolbar_buttons`](#disable_toolbar_buttons) | `&[RichEditorTool]` | Takes buttons off the toolbar |
| [`floating_toolbars`](#floating_toolbars) | `(RichEditorNode, &[RichEditorTool])` pairs | Shows tools beside the cursor in a kind of node |
| [`without_sticky_toolbar`](#without_sticky_toolbar) | | Lets the toolbar scroll away |
| [`link_protocols`](#link_protocols) | URL schemes | Allows links of more schemes |
| [`text_colors`](#text_colors) | `TextColor`s | Sets the colors of the text color tool |
| [`min_height`](#min_height), [`max_height`](#max_height) | a CSS length | Sizes the editor |
| [`file_attachments_disk`](#file_attachments_disk) | a disk's name | Where attached images go |
| [`file_attachments_directory`](#file_attachments_directory) | `&str` | The directory on that disk |
| [`file_attachments_visibility`](#file_attachments_visibility) | `FileVisibility` | Public URLs or signed ones |
| [`file_attachments_accepted_file_types`](#file_attachments_accepted_file_types) | MIME types | The images the editor takes |
| [`file_attachments_max_size_kb`](#file_attachments_max_size_kb) | `u32` | The largest image it takes |
| [`resizable_images`](#resizable_images) | | Lets the user resize images |
| [`custom_block`](#custom_block) | a `CustomBlock` type | Lets the user insert a block the application draws |
| [`mentions`](#mentions) | `Mentions<R>` | Mentions records after `@` |
| [`merge_tags`](#merge_tags) | `(tag, label)` pairs | Inserts placeholders the application fills |
| [`plugin`](#plugin) | a `RichEditorPlugin` type | Adds TipTap extensions |
| [`collaborative`](#collaborative) | | Lets several users write one shared draft |

For labels, access restrictions and shared rules, use [field options](field-basics.md) and [validation](validation.md).

## Toolbar

### `toolbar_buttons`

`RichEditor::toolbar_buttons` arranges tools into groups of buttons or dropdowns:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).toolbar_buttons(&[
    &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
    &[RichEditorTool::BulletList, RichEditorTool::OrderedList],
])
# ,)) }
# fn main() {}
```

The default toolbar includes text marks, links, H2 and H3, start/center/end alignment, blockquotes, code blocks, lists, attachments, undo and redo. Tools that do not fit move into an overflow menu.

| `RichEditorTool` | What it does |
|---|---|
| `Bold`, `Italic`, `Underline`, `Strike`, `Subscript`, `Superscript`, `Code`, `Highlight`, `Small` | Formats the selected text: `Code` as inline code, `Highlight` in a `<mark>`, `Small` as small print |
| `Link` | Links the selected text |
| `TextColor` | Colors the selected text with one of the editor's [text colors](#text_colors) |
| `Paragraph`, `Lead`, `H1` to `H6` | Turns the block into a paragraph, the lead paragraph that opens a page, or a heading |
| `AlignStart`, `AlignCenter`, `AlignEnd`, `AlignJustify` | Aligns the block's text |
| `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `HorizontalRule` | Inserts a quotation, a block of code, a list or a rule |
| `Details` | Inserts a collapsible section with its summary |
| `Table`, then `TableAddColumnBefore`, `TableAddColumnAfter`, `TableDeleteColumn`, `TableAddRowBefore`, `TableAddRowAfter`, `TableDeleteRow`, `TableMergeCells`, `TableSplitCell`, `TableToggleHeaderRow`, `TableToggleHeaderCell`, `TableDelete` | Inserts a table of three columns and two rows under a header row, then edits the table the cursor is in |
| `Grid`, then `GridAddColumnBefore`, `GridAddColumnAfter`, `GridDeleteColumn`, `GridDelete` | Inserts a grid of two columns, up to 12, then edits it; deleting a grid keeps its content |
| `AttachFiles` | Attaches images, which upload before the save |
| `CustomBlocks` | Opens a menu of the editor's [custom blocks](#custom_block) |
| `MergeTags` | Opens a menu of the editor's [merge tags](#merge_tags) |
| `ClearFormatting`, `Undo`, `Redo` | Clears the selection's formatting, and undoes or redoes a change |

[`RichEditor::toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.toolbar_buttons)

### `ToolbarButtonGroup`

`ToolbarButtonGroup` places tools in a dropdown. The trigger uses the active tool's icon or the first tool's icon when none is active. Set `icon` for a fixed trigger and `textual_buttons()` for labels in the menu. Add the group through `ToolbarItem`:

```rust,standalone_crate {preview="A Description rich editor over the Aria headphones’ text, its toolbar holding Bold, Italic and a heading dropdown."}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).toolbar_buttons::<ToolbarItem>(&[
    &[RichEditorTool::Bold.into(), RichEditorTool::Italic.into()],
    &[ToolbarButtonGroup::new("Heading", [RichEditorTool::H2, RichEditorTool::H3])
        .textual_buttons()
        .into()],
])
# ,)) }
# fn main() {}
```

[`ToolbarButtonGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToolbarButtonGroup.html)

### `disable_toolbar_buttons`

`RichEditor::disable_toolbar_buttons` removes tools from both ordinary groups and dropdowns. A dropdown disappears if it has no remaining tools.

```rust,standalone_crate {preview="A Description rich editor with the default toolbar, without subscript and superscript, over the Aria headphones’ text and bullet list."}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description)
    .disable_toolbar_buttons(&[RichEditorTool::Subscript, RichEditorTool::Superscript])
# ,)) }
# fn main() {}
```

[`disable_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.disable_toolbar_buttons)

### `floating_toolbars`

`RichEditor::floating_toolbars` assigns contextual tools to `RichEditorNode` kinds. Supported contexts include paragraphs, headings, lead paragraphs, blockquotes, code blocks, lists, images, details, tables and grids. When contexts nest, the innermost matching node supplies the toolbar.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).floating_toolbars([(
    RichEditorNode::Table,
    &[
        RichEditorTool::TableAddRowAfter,
        RichEditorTool::TableDeleteRow,
        RichEditorTool::TableToggleHeaderRow,
    ][..],
)])
# ,)) }
# fn main() {}
```

[`floating_toolbars` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.floating_toolbars)

### `without_sticky_toolbar`

`RichEditor::without_sticky_toolbar` lets the toolbar scroll with the content. Otherwise it stays at the top while the editor is in view.

[`without_sticky_toolbar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_sticky_toolbar)

### `link_protocols`

`RichEditor::link_protocols` adds URL schemes to `http`, `https`, `mailto` and `tel`. Form construction panics for invalid scheme names or `javascript`, `vbscript`, `data`, `blob` and `file`.

[`link_protocols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.link_protocols)

## Text colors

### `text_colors`

`RichEditor::text_colors` replaces the `TextColor` palette. The default uses localized red, orange, amber, green, teal, blue, violet and pink, at shade 600 in light mode and 400 in dark mode. A custom color supplies a stored key, label and CSS value; use `dark` for its dark-mode value:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description)
    .toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::TextColor]])
    .text_colors([
        TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5"),
        TextColor::new("sale", "Sale", "#dc2626").dark("#f87171"),
    ])
# ,)) }
# fn main() {}
```

Documents store declared color keys rather than CSS values. Keys permit ASCII letters, digits, `-` and `_`; invalid keys or colors prevent boot. An editor without a text-color tool retains no text colors.

[`TextColor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextColor.html)

[`text_colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.text_colors)

## Size

### `min_height`

`RichEditor::min_height` sets a CSS minimum height; the default is `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.min_height)

### `max_height`

`RichEditor::max_height` limits the editor's height and makes excess content scroll.

```rust,standalone_crate {preview="A Description rich editor 16rem tall, with empty room under the Aria headphones’ text and bullet list."}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).min_height("16rem").max_height("40rem")
# ,)) }
# fn main() {}
```

[`max_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.max_height)

## Images

The `AttachFiles` tool shares [`FileUpload`](file-upload.md) routes and tokens. It accepts PNG, JPEG, GIF and WebP images up to 12 MB by default, storing them at the private default disk's root.

Before save, attached images use local previews and carry an upload token or stored path in `data-id`. Save accepts this field's session uploads and images already belonging to the record; other IDs receive `422`. Files are copied within the transaction, and removed images are deleted after commit.

Use the public disk for images intended to appear on the store's public pages:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description)
    .file_attachments_disk("public")
    .file_attachments_directory("products/descriptions")
    .file_attachments_visibility(FileVisibility::Public)
    .file_attachments_accepted_file_types(["image/jpeg", "image/png", "image/webp"])
    .file_attachments_max_size_kb(4_096)
    .resizable_images()
# ,)) }
# fn main() {}
```

### `file_attachments_disk`

`RichEditor::file_attachments_disk` selects a disk from the application's filesystem configuration.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_disk)

### `file_attachments_directory`

`RichEditor::file_attachments_directory` chooses the directory within that disk.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_directory)

### `file_attachments_visibility`

`RichEditor::file_attachments_visibility` chooses public or signed private URLs through `FileVisibility`. The `public` disk defaults to public URLs. Private previews use signatures lasting 30 minutes.

[`file_attachments_visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_visibility)

### `file_attachments_accepted_file_types`

`RichEditor::file_attachments_accepted_file_types` limits MIME types. The server checks them against file content.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_accepted_file_types)

### `file_attachments_max_size_kb`

`RichEditor::file_attachments_max_size_kb` limits each image in kilobytes of 1,024 bytes. Upload requests also have a 16 MB server limit unless `LimitUploads` raises it.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_max_size_kb)

### `resizable_images`

`RichEditor::resizable_images` gives images resize handles and stores their selected width and height.

[`resizable_images` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.resizable_images)

## Blocks, mentions and tags

### `custom_block`

`RichEditor::custom_block` adds application-rendered content whose configuration comes from a typed form. The block struct derives `Input`, `Serialize` and `Deserialize` and implements `CustomBlock`:

| Item | Gives |
|---|---|
| `const ID` | The block's type, which the content stores, unique among an editor's blocks |
| `const LABEL` | What the tool's menu and the block's modal call it |
| `fn icon()` | The icon beside its label, none unless it returns one |
| `async fn form(form)` | The form the user fills to insert or edit the block, built for each request |
| `async fn render(&self)` | The block's HTML, which the application trusts, so it escapes what the block holds |
| `async fn preview(&self)` | What the editor shows of the block: its `render` unless it returns other HTML |

For Shop, a block can render a card for a related product:

```rust,standalone_crate {title="src/admin/blocks/product_card.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, Select};
use halogen::rich_content::CustomBlock;
use laravel::view::{Html, data, view};
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductStatus};

/// A card that suggests another product of the catalog.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ProductCard {
    pub product_id: i64,
}

impl CustomBlock for ProductCard {
    const ID: &'static str = "product-card";
    const LABEL: &'static str = "Product card";

    fn icon() -> Option<Icon> {
        Some(Icon::Package)
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        let active = Product::query()
            .filter(Product::status.eq(ProductStatus::Active))
            .order_by(Product::name.asc())
            .get()
            .await?;
        Ok(form.components((Select::new(ProductCard::product_id)
            .label("Product")
            .options(active.into_iter().map(|product| (product.id, product.name)))
            .searchable()
            .required(),)))
    }

    /// Nothing once the product is deleted.
    async fn render(&self) -> laravel::Result<Html> {
        let Some(product) = Product::find(self.product_id).await? else {
            return Ok(Html::default());
        };
        view(
            "blocks.product-card",
            data! { name => product.name, price => product.price.to_string() },
        )
        .render()
    }
}
# fn main() {}
```

Register the block on the editor and include the custom-block toolbar tool:

```rust,standalone_crate {preview="A Description rich editor whose toolbar holds Bold, Italic, Link and an insert block menu, over the Aria headphones’ text."}
# use app::*;
# use halogen::form::*;
# use halogen::rich_content::CustomBlock;
# use crate::models::Product;
# #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
# pub struct ProductCard { pub product_id: i64 }
# impl CustomBlock for ProductCard {
#     const ID: &'static str = "product-card";
#     const LABEL: &'static str = "Product card";
#     async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> { Ok(form) }
#     async fn render(&self) -> laravel::Result<laravel::view::Html> { Ok(Default::default()) }
# }
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description)
    .toolbar_buttons(&[
        &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
        &[RichEditorTool::CustomBlocks],
    ])
    .custom_block::<ProductCard>()
# ,)) }
# fn main() {}
```

Selecting a block opens its form in a modal, switching to a bottom sheet below the window's `sm` breakpoint. Insertion validates the fields and returns configuration plus preview HTML. Storage uses a `customBlock` node or `<div data-type="customBlock" data-id="product-card" data-config="{..}">`. Existing blocks fetch a preview once per configuration without rerunning insertion-form validation.

Save keeps declared block types only when their configuration decodes into the declared struct. It drops other blocks with their contents. The application trusts block-rendered HTML, so escape interpolated values in that renderer.

A block form using `unique`, uploads, relationship fields or field-policy methods receives a server error naming the field. Resource forms expose `GET` and `POST {panel}/{resource}/fields/{field}/blocks/{block}` and `POST` on `/preview`. Access requires field visibility and resource `view_any` or `create`. Editors in action modals and schema pages have no custom-block or mention routes.

[`CustomBlock` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/trait.CustomBlock.html)

[`custom_block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.custom_block)

### `mentions`

`RichEditor::mentions` offers record choices after the user types `@`, returning up to 50 title matches. Use `Mentions::searchable_columns` to change searched columns and `query_using` to narrow the scoped query:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::rich_content::Mentions;

use crate::models::{Order, Product};
# fn form(form: Form<Order>) -> Form<Order> { form.components((

RichEditor::new(Order::notes).mentions(
    Mentions::new(Product::name).searchable_columns([Product::name, Product::sku]),
)
# ,)) }
# fn main() {}
```

The mentioned model must have a resource allowing `view_any`. Searches use `GET {panel}/{resource}/fields/{field}/mentions?search=..`. Missing resources and denied listing return `403`.

Stored mentions keep the key and label chosen at insertion in `<span data-type="mention" data-id="{key}" data-label="{label}">`. The editor displays `@` followed by that label.

[`Mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/struct.Mentions.html)

[`mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.mentions)

### `merge_tags`

`RichEditor::merge_tags` declares placeholders for application rendering to replace. Typing `{{` or choosing the `MergeTags` tool opens the declared choices, displayed as `{{ First name }}`:

```rust,standalone_crate {preview="An empty order email form with a Subject input and a Message rich editor whose toolbar ends in a merge tags menu."}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, RichEditor, RichEditorTool, TextInput};
use serde::{Deserialize, Serialize};

/// What the shop fills in for each customer an email goes to.
#[derive(Clone, Copy, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum CustomerTag {
    FirstName,
    OrderNumber,
}

/// An email to the customer of an order, written in the panel.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct OrderEmail {
    pub subject: String,
    pub message: String,
}

fn form(form: Form<OrderEmail>) -> Form<OrderEmail> {
    form.components((
        TextInput::new(OrderEmail::subject).required().max_length(150),
        RichEditor::new(OrderEmail::message)
            .toolbar_buttons(&[
                &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                &[RichEditorTool::MergeTags],
            ])
            .merge_tags(CustomerTag::options()),
    ))
}
# fn main() {}
```

Each tag value must serialize as a string; otherwise form construction panics. HTML stores `<span data-type="mergeTag" data-id="first_name">`, while JSON stores a `mergeTag` node. Save keeps declared tags and enabled mentions, turning unrecognized ones into their visible plain text.

[`merge_tags` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.merge_tags)

### `plugin`

`RichEditor::plugin` registers TipTap extensions together with the content their sanitizer may preserve:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
/// Boxed notes in a description, such as "Ships in two weeks".
pub struct Callouts;

impl RichEditorPlugin for Callouts {
    const NAME: &'static str = "callouts";
    const ELEMENTS: &'static [(&'static str, &'static [&'static str])] =
        &[("aside", &["data-tone"])];
    const NODES: &'static [(&'static str, &'static [&'static str])] =
        &[("callout", &["tone"])];
}
# fn form(form: Form<Product>) -> Form<Product> { form.components((

RichEditor::new(Product::description).plugin::<Callouts>()
# ,)) }
# fn main() {}
```

The extension registration uses `NAME`. `ELEMENTS` lists permitted HTML elements and attributes, with URL attributes subject to link restrictions. `NODES` and `MARKS` list JSON names and scalar attributes.

Register the loader in an [asset module](../extending/asset-modules.md) using `registerHalogenEditorExtensions("callouts", () => import('./callouts'))` from `@halogenhq/core/registry`. The loaded module default-exports extensions and imports `@tiptap/core` through the panel's shared import map. Configure `rich_content::render` with the same plugin.

[`RichEditorPlugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/trait.RichEditorPlugin.html)

[`plugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.plugin)

## Writing together

### `collaborative`

`RichEditor::collaborative` gives each record and field a shared Yjs draft with named carets and selections. Draft storage is separate from the record. Publishing still runs the resource save's authorization, validation and version checks.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).collaborative()
# ,)) }
# fn main() {}
```

Joining requires permission to update the record and an editable field when Edit opens, including its policies and expressions. Otherwise the user receives an ordinary editor. Shared editing uses Reverb and `Panel::collaboration_drafts`; without broadcasting, the editor remains ordinary. Repeater-item and builder-block editors also remain ordinary. [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) explains setup and draft storage.

[`collaborative` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.collaborative)

## `rich_content::render`

`rich_content::render` sanitizes stored HTML or JSON, including nullable values, for display. Its `to_html().await?` returns a `laravel::view::Html` value accepted by `with_html`:

```rust,standalone_crate {title="src/store/emails.rs"}
# use app::*;
use halogen::rich_content;
use laravel::view::Html;
use serde::Deserialize;

use crate::models::{Customer, Order};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomerTag {
    FirstName,
    OrderNumber,
}

/// The email's message for `customer`, with their name and order number filled in.
async fn message(text: &str, customer: &Customer, order: &Order) -> laravel::Result<Html> {
    let first_name = customer.name.split(' ').next().unwrap_or_default().to_owned();
    rich_content::render(text)
        .merge_tags_using(move |tag: CustomerTag| match tag {
            CustomerTag::FirstName => first_name.clone(),
            CustomerTag::OrderNumber => order.number.clone(),
        })
        .to_html()
        .await
}
# fn main() {}
```

Register the same custom blocks to call their `render`; other block types are dropped. Supply a `merge_tags_using` resolver for escaped replacement text. Unrecognized tags and tags without a resolver display as `{{ name }}`. Mention labels stay as stored.

Use `file_attachments_disk` to resolve paths that lack image URLs. Private URLs last 30 minutes unless visibility selects public URLs. Match the editor's `text_colors`, `link_protocols` and plugins to retain its permitted content.

[`rich_content::render` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/fn.render.html)

## Testing

Send HTML through [`FormData`](../testing/forms.md) and check the stored value. The following test asserts that saving removes script content:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_description_keeps_no_script(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update::<ProductResource>(
            &product.slug,
            FormData::new().set(
                Product::description,
                Some("<p>Plays loud.</p><script>alert(1)</script>".to_owned()),
            ),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has(
        "products",
        json!({ "id": product.id, "description": "<p>Plays loud.</p>" }),
    )
    .await;
    Ok(())
}
```

## See also

- Reference: [`MarkdownEditor`](markdown-editor.md), for text kept as Markdown
- Reference: [`FileUpload`](file-upload.md), whose routes and tokens attachments share
- How-to: [Write rich text together](../realtime-and-collaboration/collaborative-editing.md)
- Testing: [Test forms](../testing/forms.md)
- [`RichEditor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html)
