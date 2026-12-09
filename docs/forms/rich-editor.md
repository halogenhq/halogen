---
title: RichEditor
description: A TipTap editor that writes sanitized HTML or a JSON document, with toolbars, images, custom blocks, mentions, merge tags and shared drafts.
type: reference
related:
  - forms/markdown-editor
  - forms/file-upload
  - realtime-and-collaboration/collaborative-editing
  - forms/field-basics
prerequisites:
  - forms
filament: RichEditor
preview: A product's form ending in a rich text description, with bold text and a bulleted list under the editor's toolbar.
---

`RichEditor` edits formatted content and stores HTML or a TipTap JSON document.

![A product's description in the rich editor: a toolbar of formatting buttons above two paragraphs, a heading and a bulleted list](/previews/forms/rich-editor.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Text columns store HTML; JSON columns store the editor document. Clearing produces `null` on nullable or JSON columns and an empty string on non-nullable text columns. The renderer loads the editor in a separate chunk when first needed.

**Binds to:** `String`, `serde_json::Value` and their `Option` equivalents.

**Compiles only on:** supported text and JSON columns.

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

The server sanitizes every submission against the editor's allow-list, retaining supported formatting, layout attributes and safe links. Scripts, event-handler attributes and `javascript:` links are removed. JSON nesting is limited to 100 levels.

The field's declared [protocols](#link_protocols), [plugins](#plugin), [custom blocks](#custom_block), [mentions](#mentions) and [merge tags](#merge_tags) extend what it accepts. [`rich_content::render`](#rich_contentrender) applies corresponding sanitation when displaying stored content.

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

`RichEditor` also takes every [field option](field-basics.md) and shared [validation rule](validation.md).

## Toolbar

### `toolbar_buttons`

Declares groups of buttons or dropdown items:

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

The default groups contain common text marks and links, H2 and H3, start/center/end alignment, blockquote, code block, lists, attachments, undo and redo. Overflowing buttons move to an end menu.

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

Combines tools in a dropdown. Its trigger shows the active tool's icon, falling back to the first tool. `icon` fixes that icon; `textual_buttons()` adds labels beside menu icons. Include dropdowns through `ToolbarItem`:

```rust,standalone_crate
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

Removes tools from default or declared groups, including dropdowns. Empty dropdowns are removed too.

```rust,standalone_crate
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

Associates contextual tools with a `RichEditorNode` kind. Paragraphs, headings, lead paragraphs, blockquotes, code blocks, lists, images, details, tables and grids support contextual toolbars. Nested content uses the innermost matching node.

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

Allows the toolbar to scroll away. By default, it stays at the top while the user works in the editor.

[`without_sticky_toolbar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_sticky_toolbar)

### `link_protocols`

Allows additional URL schemes alongside `http`, `https`, `mailto` and `tel`. Invalid scheme names and `javascript`, `vbscript`, `data`, `blob` or `file` panic during form construction.

[`link_protocols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.link_protocols)

## Text colors

### `text_colors`

Replaces the `TextColor` tool's default palette. Defaults use red, orange, amber, green, teal, blue, violet and pink at shade 600 in light mode and 400 in dark mode, with localized names. Each custom color has a stored key, label and CSS value; `dark` supplies a dark-mode value:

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

Content retains declared keys rather than CSS values. Keys allow ASCII letters, digits, `-` and `_`; invalid keys or colors stop boot. Without a text-color tool in its toolbars, the editor retains no text colors.

[`TextColor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextColor.html)

[`text_colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.text_colors)

## Size

### `min_height`

Sets the minimum CSS height, which defaults to `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.min_height)

### `max_height`

Caps height and scrolls excess content.

```rust,standalone_crate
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

`AttachFiles` uses [`FileUpload`](file-upload.md) routes and tokens. Defaults allow PNG, JPEG, GIF and WebP up to 12 MB at the root of the private default disk.

Attached images preview locally until saved. Their `data-id` holds an upload token or stored path. Saving accepts only this field's session uploads or images already held by the record; other IDs fail with `422`. Files are copied within the transaction, and removed images are deleted after commit.

Public store content can use the public disk:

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

Chooses the configured storage disk.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_disk)

### `file_attachments_directory`

Sets its attachment directory.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_directory)

### `file_attachments_visibility`

Selects public URLs or private signed URLs with `FileVisibility`. The `public` disk uses public URLs by default. Private preview URLs expire after 30 minutes.

[`file_attachments_visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_visibility)

### `file_attachments_accepted_file_types`

Restricts image MIME types, checked from file content on the server.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_accepted_file_types)

### `file_attachments_max_size_kb`

Sets the limit in 1,024-byte kilobytes. The server's 16 MB request limit also applies unless raised with `LimitUploads`.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_max_size_kb)

### `resizable_images`

Adds image resize handles and retains chosen width and height.

[`resizable_images` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.resizable_images)

## Blocks, mentions and tags

### `custom_block`

Adds application-rendered content configured through a typed form. The struct derives `Input`, `Serialize` and `Deserialize` and implements `CustomBlock`:

| Item | Gives |
|---|---|
| `const ID` | The block's type, which the content stores, unique among an editor's blocks |
| `const LABEL` | What the tool's menu and the block's modal call it |
| `fn icon()` | The icon beside its label, none unless it returns one |
| `async fn form(form)` | The form the user fills to insert or edit the block, built for each request |
| `async fn render(&self)` | The block's HTML, which the application trusts, so it escapes what the block holds |
| `async fn preview(&self)` | What the editor shows of the block: its `render` unless it returns other HTML |

This block renders a related product card:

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

Declare it on an editor with the custom-block toolbar tool:

```rust,standalone_crate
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

Choosing a block opens its form in a modal, or a bottom sheet below the window's `sm` breakpoint. Inserting validates its fields and returns configuration and preview HTML. Content stores a `customBlock` node or `<div data-type="customBlock" data-id="product-card" data-config="{..}">`. Existing blocks fetch previews once per configuration without revalidating their insertion form.

Saving retains only declared block types with configurations that decode into their structs. Other blocks and their contents are dropped. Block rendering is trusted application HTML, so escape interpolated values.

Block forms reject `unique`, uploads, relationship fields and field-policy methods with a server error naming the field. Resource-form routes use `GET` and `POST {panel}/{resource}/fields/{field}/blocks/{block}`, plus `POST` on `/preview`. They require field visibility and resource `view_any` or `create`. Action-modal and schema-page editors have no custom-block or mention routes.

[`CustomBlock` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/trait.CustomBlock.html)

[`custom_block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.custom_block)

### `mentions`

Offers records after `@`, searching up to 50 matches by title. `Mentions::searchable_columns` replaces the search columns, and `modify_query` narrows the scoped query:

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

The mentioned model needs a resource permitting `view_any`. Requests use `GET {panel}/{resource}/fields/{field}/mentions?search=..`; denied listing or a missing resource returns `403`.

A mention retains its selected label and key in `<span data-type="mention" data-id="{key}" data-label="{label}">`. It displays as `@` followed by that label.

[`Mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/struct.Mentions.html)

[`mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.mentions)

### `merge_tags`

Declares placeholders that application rendering can replace. Typing `{{` or using the `MergeTags` tool opens choices displayed as `{{ First name }}`:

```rust,standalone_crate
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

Tag values must serialize as strings or form construction panics. HTML stores `<span data-type="mergeTag" data-id="first_name">`; JSON uses a `mergeTag` node. Saving retains declared tags and enabled mentions, converting unrecognized ones to their displayed plain text.

[`merge_tags` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.merge_tags)

### `plugin`

Registers additional TipTap extensions and declares what their sanitizer may retain:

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

`NAME` identifies the extension registration. `ELEMENTS` declares HTML elements and attributes; URL attributes use the editor's link restrictions. `NODES` and `MARKS` declare JSON names and scalar attributes.

An [asset module](../extending/asset-modules.md) registers the loader with `registerHalogenEditorExtensions("callouts", () => import('./callouts'))` from `@halogenhq/core/registry`. Its module default-exports extensions and imports `@tiptap/core` through the panel's shared import map. Apply the same plugin to `rich_content::render` when displaying the content.

[`RichEditorPlugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/trait.RichEditorPlugin.html)

[`plugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.plugin)

## Writing together

### `collaborative`

Shares a Yjs draft per record and field, displaying participants' named carets and selections. The application stores the draft separately; publishing to the record still requires an authorized, validated, version-checked resource save.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).collaborative()
# ,)) }
# fn main() {}
```

Joining requires record-update permission and an editable field when Edit opens, including field policies and conditions. Other users receive an ordinary editor. Reverb broadcasting and `Panel::collaboration_drafts` provide shared editing; without broadcasting the control remains ordinary. Editors within repeater items or builder blocks also remain ordinary. [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) covers setup and draft handling.

[`collaborative` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.collaborative)

## `rich_content::render`

Renders stored HTML or JSON, including nullable content, through the same sanitation rules. `to_html().await?` returns `laravel::view::Html` for `with_html`:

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
        .merge_tags(move |tag: CustomerTag| match tag {
            CustomerTag::FirstName => first_name.clone(),
            CustomerTag::OrderNumber => order.number.clone(),
        })
        .to_html()
        .await
}
# fn main() {}
```

Declare matching custom blocks to invoke their `render`; undeclared blocks are dropped. A `merge_tags` closure supplies escaped replacement text. Unrecognized tags, or tags without a resolver, display as `{{ name }}`. Mentions retain their displayed label.

Set `file_attachments_disk` to resolve image paths without URLs. Private URLs are signed for 30 minutes unless visibility makes them public. Supply the editor's `text_colors`, `link_protocols` and plugins to preserve the same permitted content.

[`rich_content::render` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/fn.render.html)

## Testing

Submit HTML with [`FormData`](../testing/forms.md) and inspect the saved value. This test verifies that script content is removed:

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
