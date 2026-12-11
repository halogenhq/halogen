---
title: RichEditor
description: RichEditor edits formatted content stored as HTML text or a TipTap JSON document.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: RichEditor
---

`RichEditor` edits formatted content stored as HTML text or a TipTap JSON document.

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

**Binds to:** `String`, `serde_json::Value` and nullable variants.

**Compiles only on:** `RichContent` columns. Text columns store HTML and JSON columns store documents. Clearing produces `null` for nullable or JSON columns and an empty string for non-nullable text. The renderer loads the editor chunk on first use.

<details>
<summary>Compiler rejection</summary>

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

Server sanitation retains supported formatting and safe links and removes scripts, event handlers and unsafe schemes. JSON nesting is bounded at 100 levels. Blocks, mentions, placeholders and plugins extend the accepted content explicitly; displaying stored content should use matching rendering rules.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Toolbar commands](#toolbar_buttons) | `toolbar_buttons` | groups of `RichEditorTool` or `ToolbarItem` | Choose grouped editing commands and their order. |
| [Removed commands](#without_toolbar_buttons) | `without_toolbar_buttons` | — | Remove the supplied tools from the toolbar, including dropdown groups. |
| [Contextual commands](#floating_toolbars) | `floating_toolbars` | `(RichEditorNode, &[RichEditorTool])` pairs | Assign tools to `RichEditorNode` contexts beside the cursor. |
| [Scrolling toolbar](#without_sticky_toolbar) | `without_sticky_toolbar` | — | Let the toolbar scroll away with the document instead of staying visible while the editor is on screen. |
| [Allowed link schemes](#link_protocols) | `link_protocols` | URL schemes | Extend `http`, `https`, `mailto` and `tel` with additional URL schemes. |
| [Text palette](#text_colors) | `text_colors` | `TextColor`s | Supply named `TextColor` entries and optional dark appearances. |
| [Minimum editor height](#min_height) | `min_height` | a CSS length | Set the CSS minimum height. |
| [Maximum editor height](#max_height) | `max_height` | a CSS length | Cap the editor’s CSS height and scroll overflow inside it. |
| [Attachment disk](#file_attachments_disk) | `file_attachments_disk` | a disk's name | Store images on a configured disk. |
| [Attachment directory](#file_attachments_directory) | `file_attachments_directory` | `&str` | Store image attachments beneath the supplied directory on their disk. |
| [Attachment URLs](#file_attachments_visibility) | `file_attachments_visibility` | `FileVisibility` | Choose public or signed private image URLs through `FileVisibility`. |
| [Attachment types](#file_attachments_accepted_file_types) | `file_attachments_accepted_file_types` | MIME types | Restrict attachments by MIME type, checked from file content. |
| [Attachment size](#file_attachments_max_size_kb) | `file_attachments_max_size_kb` | `u32` | Limit each image in 1,024-byte kilobytes. |
| [Image resizing](#resizable_images) | `resizable_images` | — | Expose image resize handles and retain the resulting width and height in content. |
| [Custom content blocks](#custom_block) | `custom_block` | a `CustomBlock` type | Register a typed `CustomBlock` and include the CustomBlocks tool. |
| [Record mentions](#mentions) | `mentions` | `Mentions<R>` | Offer scoped related records after `@`. |
| [Merge placeholders](#merge_tags) | `merge_tags` | `(tag, label)` pairs | Declare `(tag, label)` pairs available through `{{` or the MergeTags tool. |
| [Editor extensions](#plugin) | `plugin` | a `RichEditorPlugin` type | Register a `RichEditorPlugin` whose `NAME` identifies its frontend loader and whose `ELEMENTS`, `NODES` and `MARKS` declare preserved content. |
| [Shared editing](#collaborative) | `collaborative` | — | Join a shared Yjs draft per record and field when update and field access allow it. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Toolbar

Default tools include common marks, links, H2 and H3, start/center/end alignment, blockquotes, code blocks, lists, attachments, undo and redo. Additional tools cover headings through H6, tables and their cells, grids up to 12 columns, details, text color, merge tags and custom blocks. Tools that do not fit move into overflow.

### Toolbar commands [#toolbar_buttons]

Choose grouped editing commands and their order. The rich editor also accepts `ToolbarItem` dropdown groups.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`RichEditor::toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.toolbar_buttons)

### Toolbar dropdowns [#toolbarbuttongroup]

Group tools under a dropdown trigger. The active tool supplies its icon unless `icon` overrides it; `textual_buttons()` displays menu labels.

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

### Removed commands [#without_toolbar_buttons]

Remove the supplied tools from the toolbar, including dropdown groups. A dropdown disappears when no tools remain.

```rust,standalone_crate {preview="A Description rich editor with the default toolbar, without subscript and superscript, over the Aria headphones’ text and bullet list."}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description)
    .without_toolbar_buttons(&[RichEditorTool::Subscript, RichEditorTool::Superscript])
# ,)) }
# fn main() {}
```

[`without_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_toolbar_buttons)

### Contextual commands [#floating_toolbars]

Assign tools to `RichEditorNode` contexts beside the cursor. When contexts nest, the innermost matching node supplies the toolbar.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Scrolling toolbar [#without_sticky_toolbar]

Let the toolbar scroll away with the document instead of staying visible while the editor is on screen.

[`without_sticky_toolbar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_sticky_toolbar)

### Allowed link schemes [#link_protocols]

Extend `http`, `https`, `mailto` and `tel` with additional URL schemes. Invalid schemes and `javascript`, `vbscript`, `data`, `blob` or `file` stop boot.

[`link_protocols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.link_protocols)

## Text colors

Default colors use localized red, orange, amber, green, teal, blue, violet and pink. Their light shade is 600 and dark shade 400. A custom palette stores stable keys and supplies CSS values for each appearance.

### Text palette [#text_colors]

Supply named `TextColor` entries and optional dark appearances. Documents store declared keys rather than arbitrary CSS. Invalid keys or colors stop boot; colors are retained only with a text-color tool.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`TextColor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextColor.html)
[`text_colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.text_colors)

## Size

Set the control’s dimensions within its parent layout.

### Minimum editor height [#min_height]

Set the CSS minimum height. Without an override, the editor starts at `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.min_height)

### Maximum editor height [#max_height]

Cap the editor’s CSS height and scroll overflow inside it.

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

The attachment tool accepts PNG, JPEG, GIF and WebP up to 12 MB on the private default disk. Each image carries a session upload token or stored path in `data-id`; save accepts matching uploads or images already owned by the record. Foreign IDs fail with `422`. Removed images are deleted after commit. Use a public disk for content destined for public store pages.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Attachment disk [#file_attachments_disk]

Store images on a configured disk. Rich content uses the private default disk; Markdown attachments default to the public disk and save public URLs.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_disk)

### Attachment directory [#file_attachments_directory]

Store image attachments beneath the supplied directory on their disk.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_directory)

### Attachment URLs [#file_attachments_visibility]

Choose public or signed private image URLs through `FileVisibility`. Private URLs expire after 30 minutes.

[`file_attachments_visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_visibility)

### Attachment types [#file_attachments_accepted_file_types]

Restrict attachments by MIME type, checked from file content. Defaults accept PNG, JPEG, GIF and WebP.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_accepted_file_types)

### Attachment size [#file_attachments_max_size_kb]

Limit each image in 1,024-byte kilobytes. The default is 12,288 KB; the server request limit also applies.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_max_size_kb)

### Image resizing [#resizable_images]

Expose image resize handles and retain the resulting width and height in content.

[`resizable_images` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.resizable_images)

## Blocks, mentions and tags

A content block renders application HTML from typed configuration. Mentions retain an inserted record label, while merge placeholders are resolved when content is displayed. Choose each extension according to whether the stored document needs configuration, a record identity or replacement text.

### Custom content blocks [#custom_block]

A `CustomBlock` input implements `ID`, `LABEL`, its form and asynchronous rendering. Optional icon and preview methods customize insertion. Block HTML is trusted application output, so escape interpolated values. Undeclared types or invalid configurations are dropped on save. Resource field routes authorize block insertion and previews; action modals and schema pages have no block or mention routes. Block forms reject unique rules, uploads, relationship fields and field-policy methods.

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

[`CustomBlock` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/trait.CustomBlock.html)
[`custom_block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.custom_block)

### Record mentions [#mentions]

Offer scoped related records after `@`. The related resource must permit `view_any`; missing resources or denied listing return `403`. Stored mentions retain the key and insertion-time label.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`Mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/struct.Mentions.html)
[`mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.mentions)

### Merge placeholders [#merge_tags]

Declare `(tag, label)` pairs available through `{{` or the MergeTags tool. Tag values must serialize as strings. Save keeps declared tags and converts unknown tags to visible text.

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

[`merge_tags` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.merge_tags)

### Editor extensions [#plugin]

Declare a `RichEditorPlugin` with its name and accepted HTML elements, JSON nodes and marks. Register the corresponding lazy extension loader in an [asset module](../extending/asset-modules.md). Configure the stored-content renderer with the same plugin; URL attributes still obey the scheme restrictions.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

[`RichEditorPlugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/trait.RichEditorPlugin.html)
[`plugin` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.plugin)

## Writing together

Shared editing synchronizes a draft rather than publishing the record. A denied join, missing broadcasting or an editor inside a repeater or builder leaves an ordinary editor. [Collaborative editing](../realtime/collaborative-editing.md) covers storage and transport.

### Shared editing [#collaborative]

Join a shared Yjs draft per record and field when update and field access allow it. Reverb and configured collaboration-draft storage carry edits; publishing still requires a resource save and version check.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
RichEditor::new(Product::description).collaborative()
# ,)) }
# fn main() {}
```

[`collaborative` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.collaborative)

## Rendering stored content [#rich_contentrender]

`rich_content::render` accepts stored HTML, JSON and nullable content. Match the editor’s blocks, plugins, link schemes and colors, then call `to_html().await?`. A `merge_tags_with` resolver returns escaped replacement text; unresolved placeholders remain visible. Undeclared custom blocks are dropped. Configure the attachment disk for image paths without URLs; private URLs expire after 30 minutes.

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
        .merge_tags_with(move |tag: CustomerTag| match tag {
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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
