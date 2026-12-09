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

`RichEditor` is a field that edits formatted text in a TipTap editor and writes it to one column as HTML or as TipTap's JSON document.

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

The editor writes HTML to a `String` column and TipTap's JSON document to a `serde_json::Value` column. An empty editor writes `null` to a nullable column or a JSON one, and an empty string to a `String` column. The page loads the editor in a chunk of its own the first time a form shows one, and below the `md` breakpoint it writes at 16 pixels, so a phone doesn't zoom in.

**Binds to:** `String`, `serde_json::Value`, or an `Option` of either.

**Compiles only on those columns.**

<details>
<summary><code>RichEditor</code> on a <code>Decimal</code> column</summary>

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

Whatever the browser sends, the server sanitizes every save against an allow-list of what the editor writes: its marks and blocks, tables, grids and collapsible sections, their alignments and column widths, the text colors it offers, and links whose scheme is `http`, `https`, `mailto`, `tel` or one of the field's [`link_protocols`](#link_protocols). No `<script>`, `onerror` attribute or `javascript:` link reaches the database, and a JSON document's nodes nest 100 deep at most. Only what the field declares widens the list: its [plugins](#plugin), [custom blocks](#custom_block), [mentions](#mentions) and [merge tags](#merge_tags). [`rich_content::render`](#rich_contentrender) cleans stored content with the same list.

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

`RichEditor` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## Toolbar

### `toolbar_buttons`

Lays the toolbar out in groups of buttons. An editor that sets none shows Bold, Italic, Underline, Strike, Subscript, Superscript and Link; H2 and H3; the three alignments; Blockquote, CodeBlock, BulletList and OrderedList; AttachFiles; and Undo and Redo. Buttons that don't fit the toolbar's width move into a menu at its end.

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

Gathers several tools in a dropdown of the toolbar. Its trigger shows the icon of whichever of its tools is active at the cursor, or its first tool's, unless `icon(Icon::Heading2)` fixes one. `textual_buttons()` lists its tools by label beside their icons. A dropdown goes among the tools as a `ToolbarItem`, so a toolbar that holds one names that type:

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

Takes tools off the default toolbar, or off the one `toolbar_buttons` set, including out of its dropdowns. A dropdown that it empties goes too.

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

### `floating_toolbars`

Shows tools beside the cursor while it sits in a node of a kind: a `Paragraph`, `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` or `Grid` of `RichEditorNode`. Where nodes nest, as a table in a grid, the innermost node's toolbar shows. A size chart in a product's description keeps its table tools at hand:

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

### `without_sticky_toolbar`

While the user works in the editor, the toolbar stays at the top of the view. `without_sticky_toolbar()` lets it scroll away with the content.

### `link_protocols`

Lets links take URL schemes beyond `http`, `https`, `mailto` and `tel`, as `link_protocols(["ftp"])`. A scheme that runs script or embeds content (`javascript`, `vbscript`, `data`, `blob` or `file`) panics while the panel builds the form, and so does text that isn't a scheme.

## Text colors

### `text_colors`

The `TextColor` tool offers Tailwind's red, orange, amber, green, teal, blue, violet and pink by default, at their 600 shades in light mode and their 400 shades in dark mode, named in the user's language. `text_colors` offers others in their place: each `TextColor` has the key the content stores, its label and its CSS color, and `dark` gives it another color in dark mode.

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

The content keeps only keys the editor offers, so a color's CSS can change without touching the text that uses it. A key with anything but ASCII letters, digits, `-` and `_`, or a color that isn't valid CSS, panics while the panel builds the form. An editor whose toolbars lack the tool keeps no color.

[`TextColor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextColor.html)

## Size

### `min_height`

The editor's least height, a CSS length. It's `10rem` unless set.

### `max_height`

The editor's greatest height, past which its content scrolls.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).min_height("16rem").max_height("40rem")
# ,)) }
# fn main() {}
```

## Images

The `AttachFiles` tool uploads images for the field as a [`FileUpload`](file-upload.md) uploads its files, through the same routes and tokens. Unless the options below say otherwise, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB and stores them at the root of the default disk, which is private.

Until a save stores it, an image the user attached shows from the browser's own preview. The content keeps each image's path in its `data-id`. A save refuses with a `422` an ID that is neither a token uploaded for the field in this session nor an image the record already holds. It stores each upload inside its transaction and, once that commits, deletes the images that the save took out of the content.

The store's product pages show their images to everyone, so they keep public URLs:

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

Stores the images on the disk of that name, as `config/filesystems` configures it.

### `file_attachments_directory`

Stores the images in that directory of the disk.

### `file_attachments_visibility`

`FileVisibility::Public` keeps each image's public URL in the content, as the disk named `public` does by default. A private image shows through a signed URL that lasts 30 minutes.

### `file_attachments_accepted_file_types`

Takes only images of these MIME types, which the server checks against each file's content.

### `file_attachments_max_size_kb`

Takes images of at most that many kilobytes of 1,024 bytes. An upload request also stays under the server's upload limit, 16 MB unless `LimitUploads` raises it.

### `resizable_images`

Gives each image handles by which the user resizes it, and stores its width and height.

## Blocks, mentions and tags

### `custom_block`

A custom block is content the application draws. The user inserts it through a form, the content stores the form's values, and the server previews the block in the editor and renders it on your pages. The block is a struct that derives `halogen::Input`, `Serialize` and `Deserialize`, and implements `halogen::rich_content::CustomBlock`:

| Item | Gives |
|---|---|
| `const ID` | The block's type, which the content stores, unique among an editor's blocks |
| `const LABEL` | What the tool's menu and the block's modal call it |
| `fn icon()` | The icon beside its label, none unless it returns one |
| `async fn form(form)` | The form the user fills to insert or edit the block, built for each request |
| `async fn render(&self)` | The block's HTML, which the application trusts, so it escapes what the block holds |
| `async fn preview(&self)` | What the editor shows of the block: its `render` unless it returns other HTML |

A product's description points shoppers at a product that goes with it, as a card that the store draws from the product as it stands:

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

`custom_block::<ProductCard>()` declares the block on an editor whose toolbar holds `RichEditorTool::CustomBlocks`:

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

The tool lists the editor's blocks, and the one the user picks opens its form in a modal, a sheet from the bottom of the screen below the `sm` breakpoint. On insert, the server validates the values by the form's rules, shows errors under their fields, and answers with the block's config and preview. The content stores the block as `<div data-type="customBlock" data-id="product-card" data-config="{..}">`, or as a `customBlock` node in a JSON document. A block the content already holds shows its preview, fetched once per config, without the form's rules.

A save keeps a block only when the editor declares its type and its config decodes into the block's struct. Any other block is dropped with whatever it holds.

The form takes only fields of its own: a field that is `unique`, uploads files, picks a relationship, or carries `visible_to` or `editable_by` turns the form's request into a server error that names the field. Three routes serve each block, `GET` and `POST` on `{panel}/{resource}/fields/{field}/blocks/{block}` and `POST` on its `/preview`; each requires the user to see the field and the resource's policy to allow `view_any` or `create`. These routes, like the mentions' below, serve a resource's create and edit forms, so an editor in an action's modal or on a schema page offers neither custom blocks nor mentions.

[`CustomBlock` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/trait.CustomBlock.html)

### `mentions`

Lets the user mention a record by typing `@`. While they type, the editor asks the server for up to 50 records whose title column contains the text. `Mentions::searchable_columns` searches other columns instead, and `Mentions::modify_query(|query, user: &User| ..)` narrows the records further. The team notes on an order which product went out in place of another:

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

The records come from the panel's resource of the mentioned model, within its query scope, and only for a user whose policy allows `view_any`. The search is a request to `GET {panel}/{resource}/fields/{field}/mentions?search=..`, which answers `403` when the user may not list those records or the panel has no resource for their model. The content stores a mention as `<span data-type="mention" data-id="{key}" data-label="{label}">`, with the record's label at that moment, and shows it as `@` and the label.

[`Mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/struct.Mentions.html)

### `merge_tags`

Lets the user insert placeholders that the application fills in when it renders the content, such as a customer's first name in an email. The user types `{{` or picks a tag from the `RichEditorTool::MergeTags` tool, and the editor shows the tag as `{{ First name }}`. Tags are values of a type whose serde form is the tag's name, each with its label, as an enum that derives `HasLabel` and `HasOptions` lists them:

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

The content stores a tag by its name, as `<span data-type="mergeTag" data-id="first_name">`, or as a `mergeTag` node. A tag that doesn't serialize as a string panics while the panel builds the form. A save keeps only the tags the editor declares, and mentions only in an editor that declares them: every other one turns into the plain text it showed, so a placeholder the application doesn't fill never reaches a reader.

### `plugin`

A plugin brings TipTap extensions to an editor, for a node or a mark the editor doesn't write on its own, such as a callout. It implements `halogen::form::RichEditorPlugin`:

- `NAME`, under which the extensions are registered;
- `ELEMENTS`, the HTML elements the extensions write, each with the attributes it keeps; a URL attribute such as `href` keeps only the URLs the editor's links accept;
- `NODES` and `MARKS`, the JSON nodes and marks the extensions write, each with its attributes, whose values are strings, numbers or booleans.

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

The editor's sanitizer then keeps what the plugin declares, and `rich_content::render(..).plugin::<Callouts>()` keeps the same when a page renders the content. Your [asset module](../extending/asset-modules.md) registers the extensions with `registerHalogenEditorExtensions("callouts", () => import('./callouts'))` from `@halogenhq/core/registry`. The module's default export is the list of extensions, which import `@tiptap/core` as the panel's import map shares it, so they run on the editor's own copy.

[`RichEditorPlugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/trait.RichEditorPlugin.html)

## Writing together

### `collaborative`

Lets the users who may edit a record write the field together, each seeing the others' carets and selections with their names. The field becomes one shared Yjs document per record and field, which never saves on its own. It is a draft that the panel keeps in a table of your application. The record changes only when someone saves through the resource's update, with its policy, validation and version check.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).collaborative()
# ,)) }
# fn main() {}
```

A user joins the document only when the policy lets them `update` the record. The field must also be theirs to write on the edit page as it opens: not hidden by `visible_to`, not read-only for them, and not hidden or disabled by a condition. Anyone else edits the field alone, as a plain editor. The panel must broadcast through Reverb and keep drafts with `Panel::collaboration_drafts`; without broadcasting, the field is a plain editor. An editor inside a repeater's or a builder's items stays a plain editor. [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) covers the setup, attachments, autosave and pruning.

## `rich_content::render`

Turns stored content into the HTML that one of your pages shows, such as the store's product page or an email. It takes the content as its column holds it, HTML in a `String` or a JSON document in a `serde_json::Value`, or an `Option` of either, and sanitizes it with the editor's allow-list first, whatever wrote it. `to_html().await?` returns a `laravel::view::Html`, which a view takes with `with_html`:

- `custom_block::<ProductCard>()` draws each block of that type with its `render`; a block of a type the renderer doesn't declare is dropped.
- `merge_tags(|tag: CustomerTag| ..)` replaces each tag with the text the closure returns, escaped. A tag that doesn't decode into the closure's type, and every tag when `merge_tags` is absent, shows as `{{ name }}`.
- A mention renders as the editor shows it: `@` and its label.
- `file_attachments_disk` gives each image that holds a path and no URL, as a private disk's images do, a URL on that disk, signed for 30 minutes unless `file_attachments_visibility` makes it public.
- `text_colors`, `link_protocols` and `plugin` keep what the editor that wrote the content keeps.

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

[`rich_content::render` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/fn.render.html)

## Testing

Send HTML with [`FormData`](../testing/forms.md) and check what the database keeps. A script in a product's description never reaches the table:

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
