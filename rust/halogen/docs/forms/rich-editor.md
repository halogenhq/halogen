# Rich Editor

Let your team format text with headings, lists, links and images, and render it on your site.

## Introduction

A rich editor lets your team format text as they would in a word processor. You may add it for a text column:

```rs title="src/admin/resources/products.rs" preview="A Description editor holding a sentence with bold words and a list, under a toolbar of formatting buttons."
use halogen::form::{Form, RichEditor};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([RichEditor::new(Product::description)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

The column holds HTML. When someone saves the form, the server keeps only the formatting that the editor can write, and removes the rest. Content that nobody changed stays as it is stored. An empty editor saves null, or an empty string if the column can't be null.

You may store a JSON document instead of HTML. Give the column the type `serde_json::Value`, or an `Option` of one. The document has the format of TipTap, the library that the editor is built on.

If your team prefers to write Markdown, use a [Markdown editor](markdown-editor.md). For text without formatting, use a [textarea](textarea.md).

Like every field, a rich editor has methods for its [label, help and required mark](fields.md).

## Customizing the toolbar

You may choose the buttons using the `toolbar_buttons` method. Each list is a group, and a line separates it from the next:

```rs title="src/admin/resources/products.rs" preview="An editor with five buttons, for bold, italic, links and two kinds of list."
RichEditor::new(Product::description).toolbar_buttons(&[
    &[
        RichEditorTool::Bold,
        RichEditorTool::Italic,
        RichEditorTool::Link,
    ],
    &[RichEditorTool::BulletList, RichEditorTool::OrderedList],
]),
```

On a narrow screen, the buttons that don't fit move into a menu at the end of the toolbar. When someone points at a button, they see its name and its keyboard shortcut.

### Available buttons

This table lists the buttons and says which ones the toolbar has by default. The names are those of `RichEditorTool`, such as `RichEditorTool::Bold`:

| Buttons | In the default toolbar |
|---|---|
| `Bold`, `Italic`, `Underline`, `Strike`, `Subscript`, `Superscript`, `Link` | Yes |
| `Code`, `Highlight`, `TextColor`, `Small`, `ClearFormatting` | No |
| `H2`, `H3` | Yes |
| `H1`, `H4`, `H5`, `H6`, `Paragraph`, `Lead` | No |
| `AlignStart`, `AlignCenter`, `AlignEnd` | Yes |
| `AlignJustify` | No |
| `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList` | Yes |
| `HorizontalRule`, `Details`, `Table`, `Grid` | No |
| `AttachFiles`, `Undo`, `Redo` | Yes |
| `CustomBlocks`, `MergeTags` | No |

Some names need an explanation:

- `Lead` marks an opening paragraph.
- `Details` adds a section that the reader can fold.
- `Table` inserts a table of three columns and two rows.
- `Grid` puts text in two columns.

There are more buttons, which change a table or a grid that is already there. Their names start with `Table` and `Grid`, such as `TableAddRowAfter` and `GridDeleteColumn`. They fit best in a [floating toolbar](#showing-tools-beside-the-text).

### Removing buttons

To keep the default toolbar without a few buttons, use `without_toolbar_buttons`:

```rs title="src/admin/resources/products.rs" preview="The default toolbar without the subscript and superscript buttons."
RichEditor::new(Product::description).without_toolbar_buttons(&[
    RichEditorTool::Subscript,
    RichEditorTool::Superscript,
]),
```

This also removes the buttons from any menu that holds them.

### Grouping buttons in a menu

You may put several buttons under one menu using `ToolbarButtonGroup::new`. Convert each item with `into`, so buttons and menus may share a list:

```rs title="src/admin/resources/products.rs" preview="An editor with an open Heading menu that lists Heading 2 and Heading 3, beside an alignment menu."
RichEditor::new(Product::description).toolbar_buttons::<ToolbarItem>(&[
    &[RichEditorTool::Bold.into(), RichEditorTool::Italic.into()],
    &[
        ToolbarButtonGroup::new(
            "Heading",
            [RichEditorTool::H2, RichEditorTool::H3],
        )
        .icon(Icon::Type)
        .textual_buttons()
        .into(),
        ToolbarButtonGroup::new(
            "Alignment",
            [
                RichEditorTool::AlignStart,
                RichEditorTool::AlignCenter,
                RichEditorTool::AlignEnd,
            ],
        )
        .into(),
    ],
]),
```

By default, a menu shows its buttons as icons. The `textual_buttons` method adds their names, as in the heading menu above.

The menu itself shows the icon of the button that is active in the text. You may choose an icon that stays the same using the `icon` method.

### Showing tools beside the text

A floating toolbar appears next to the text while the cursor is in a certain place, such as a table. You may add one using `floating_toolbars`. In this example, your team inserts a table from the main toolbar, then changes its rows from the floating one:

```rs title="src/admin/resources/products.rs" preview="A table of product features, with a floating toolbar of three buttons above the cell that holds the cursor."
RichEditor::new(Product::description)
    .toolbar_buttons(&[
        &[RichEditorTool::Bold, RichEditorTool::Italic],
        &[RichEditorTool::Table],
    ])
    .floating_toolbars([(
        RichEditorNode::Table,
        &[
            RichEditorTool::TableAddRowAfter,
            RichEditorTool::TableDeleteRow,
            RichEditorTool::TableToggleHeaderRow,
        ][..],
    )]),
```

List every floating toolbar in one call, since a second call replaces the first.

A place is a value such as `RichEditorNode::Paragraph`. You may also choose `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` or `Grid`. If the cursor is in two of them, the innermost one shows its toolbar.

### Letting the toolbar scroll away

By default, the toolbar stays in view while your team scrolls through a long text. You may turn this off using `without_sticky_toolbar`:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description).without_sticky_toolbar(),
```

## Setting the height

By default, the editor is 10rem tall and grows with its text. You may choose the height it starts at and the height it stops at using `min_height` and `max_height`:

```rs title="src/admin/resources/products.rs" preview="An editor with room for more text under a short description."
RichEditor::new(Product::description)
    .min_height("16rem")
    .max_height("40rem"),
```

Longer text scrolls inside the editor. Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit the characters of the text using `max_length`, and ask for a few of them using `min_length`. Show [the count](fields.md#counting-characters) below the editor, so that your team sees what's left:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description)
    .max_length(300)
    .below_content(Slot::character_count()),
```

Only the text counts, the captions of images included. Formatting, links, images and line ends don't, and a mention counts as the name it shows. The editor lets someone write past the limit, where the count turns red, and the save asks for a shorter text.

## Choosing the text colors

By default, the `TextColor` button offers eight colors. You may offer your own using the `text_colors` method. The button isn't in the default toolbar, so add it too:

```rs title="src/admin/resources/products.rs" preview="An open color menu offering the default color, Brand and Sale, over a description with colored words."
RichEditor::new(Product::description)
    .toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::TextColor]])
    .text_colors([
        TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5"),
        TextColor::new("sale", "Sale", "#dc2626").dark("#f87171"),
    ]),
```

Each color has a name, a label and a CSS color. The `dark` method sets the color for dark mode. Without it, both modes use the same one.

The text stores the name, so you may change the color later. If you remove a color from the list, the text loses it the next time someone saves. A name may hold letters, digits, hyphens and underscores.

To keep the default colors and add your own, start from `TextColor::defaults()`.

## Allowing other links

By default, a link may start with `http`, `https`, `mailto` or `tel`. You may allow others using the `link_protocols` method:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description).link_protocols(["sms"]),
```

You can't allow a protocol that may run code or hold a file, such as `javascript` or `data`. If you list one, the panel doesn't start.

## Adding images

Your team may add an image with the `AttachFiles` button, paste it into the text or drop it where it goes. By default, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. If you leave the button out of the toolbar, the editor takes no images.

You may choose the types using `file_attachments_accepted_file_types` and the largest size using `file_attachments_max_size`. The size is a number of kilobytes, each of 1,024 bytes:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description)
    .file_attachments_accepted_file_types(["image/jpeg", "image/png"])
    .file_attachments_max_size(4_096),
```

The upload also has to fit your server's own limit. In Laravel, this is 16 MB unless you raise it with `LimitUploads`.

### Choosing where images go

By default, images go to the root of your application's default disk. You may choose another disk using `file_attachments_disk` and a folder using `file_attachments_directory`. The `file_attachments_visibility` method chooses between public and signed URLs:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description)
    .file_attachments_disk("s3")
    .file_attachments_directory("products/descriptions")
    .file_attachments_visibility(FileVisibility::Public),
```

By default, images are private, and the editor shows them with signed URLs that work for at least 30 minutes. If you choose the disk named `public`, they have public URLs. For any other public disk, set the visibility yourself, as above.

The text keeps the path of a private image, not its URL. Use Halogen to [render the text](#rendering-the-text), so each image gets a URL that works.

### Describing an image

When someone selects an image, a button lets them write its alternative text. A screen reader reads this text aloud, and a browser shows it if the image doesn't load.

An image that someone adds has an empty text, which tells a screen reader to skip it. That suits an image that is only a decoration. Your site receives the text in the `alt` attribute of the image.

### Captioning an image

When someone selects an image, the **Caption** button opens a line below it for words that every reader sees, such as who took the photo. They may format these words and link them. The down arrow moves from a selected image into its caption, Enter goes on below the image, and Backspace in an empty caption removes the caption alone.

A caption doesn't replace the alternative text, so write both for an image that says something. Your site receives the image and its caption in a `<figure>`, with the words in its `<figcaption>`. An image without a caption stays a plain `<img>`.

### Resizing images

You may let your team drag an image to another size using the `resizable_images` method:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description).resizable_images(),
```

The image keeps its proportions, and the text stores its width and height.

### Removing images

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. If your site still needs them then, use `without_deleting_files_with_record`:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description).without_deleting_files_with_record(),
```

## Inserting custom blocks

You may let your team insert blocks of your own, such as a card that suggests another product. A block has a form for its values and a function that returns its HTML.

Implement `CustomBlock` on a struct that holds the values. Derive `halogen::Input` on it, so the select can use `ProductCard::product_id`. The `label` method names the block in the menu, `form` returns its fields and `render` returns its HTML:

```rs title="src/admin/blocks/product_card.rs"
use halogen::Icon;
use halogen::form::{Form, Select};
use halogen::i18n::Label;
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

    fn label() -> Label {
        "Product card".into()
    }

    fn icon() -> Option<Icon> {
        Some(Icon::Package)
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        let active = Product::query()
            .filter(Product::status.eq(ProductStatus::Active))
            .order_by(Product::name.asc())
            .get()
            .await?;
        Ok(form.components([Select::new(ProductCard::product_id)
            .label("Product")
            .options(active.into_iter().map(|product| (product.id, product.name)))
            .searchable()
            .required()]))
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
```

The `icon` is optional. The form is built each time the window opens, so its options may come from the database.

The form can't upload files or choose records through a relationship. Its fields can't use `unique` or a [policy](../users/authorization.md). 

:::warning
Halogen shows the block's HTML as you return it. Render it with a view, which escapes the values.
:::

Then add the block to the editor using `custom_block`, and add the `CustomBlocks` button to the toolbar:

```rs title="src/admin/resources/products.rs" preview="An open Insert a block menu that offers Product card."
RichEditor::new(Product::description)
    .toolbar_buttons(&[
        &[
            RichEditorTool::Bold,
            RichEditorTool::Italic,
            RichEditorTool::Link,
        ],
        &[RichEditorTool::CustomBlocks],
    ])
    .custom_block::<ProductCard>(),
```

The text stores the block's ID and its values. If you remove a block from the editor, the text loses it the next time someone saves.

### Changing the preview

By default, a block looks the same in the editor as on your site. You may show something shorter in the editor using `preview`:

```rs title="src/admin/blocks/product_card.rs"
async fn preview(&self) -> laravel::Result<Html> {
    let product = Product::find(self.product_id).await?;
    let name = product.map(|product| product.name).unwrap_or_default();
    view("blocks.product-card-preview", data! { name => name }).render()
}
```

### Showing blocks on the View page

If the resource has an [infolist](../infolists/index.md), name the block on the [text entry](../infolists/text-entry.md) that shows the HTML using `custom_block`:

```rs title="src/admin/resources/products.rs"
TextEntry::new(Product::description)
    .html()
    .custom_block::<ProductCard>(),
```

The page shows the HTML that the block returns, as your site does. It leaves out a block that the entry doesn't name. Without an infolist, the View page shows the blocks of the editor as the editor previews them.

## Mentioning records

You may let your team mention a record by typing `@` and a few letters of its name. Pass the column to show to `Mentions::new`. The editor searches that column, unless you list the columns to search with `searchable_columns`:

```rs title="src/admin/resources/orders.rs"
RichEditor::new(Order::notes).mentions(
    Mentions::new(Product::name)
        .searchable_columns([Product::name, Product::sku]),
),
```

The model needs a [resource](../resources/index.md) in the same panel. The editor only offers the records that this resource lets the user list, up to 50 at a time.

The text stores the record's key and the name it had at that moment. If the record is renamed later, the mention keeps the old name.

You may offer only some of the records using `scope`. Your function receives the query:

```rs title="src/admin/resources/orders.rs"
RichEditor::new(Order::notes).mentions(Mentions::new(Product::name).scope(
    |products| products.filter(Product::status.eq(ProductStatus::Active)),
)),
```

If the choice depends on the user, use `query_with`. Its function also receives the user.

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in an email. Pass the names and labels to `merge_tags`:

```rs title="src/admin/actions/email_customer.rs" preview="An open Insert a merge tag menu that offers First name and Order number."
use halogen::HasOptions;
use halogen::form::{Form, RichEditor, RichEditorTool};
use serde::{Deserialize, Serialize};

/// What the shop fills in for each customer an email goes to.
#[derive(
    Clone, Copy, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum CustomerTag {
    FirstName,
    OrderNumber,
}

/// An email to the customer of an order, written in the panel.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct OrderEmail {
    pub message: String,
}

pub fn form(form: Form<OrderEmail>) -> Form<OrderEmail> {
    form.components([RichEditor::new(OrderEmail::message)
        .toolbar_buttons(&[
            &[
                RichEditorTool::Bold,
                RichEditorTool::Italic,
                RichEditorTool::Link,
            ],
            &[RichEditorTool::MergeTags],
        ])
        .merge_tags(CustomerTag::options())])
}
```

Your team types `{{` to insert a tag. They may also use the `MergeTags` button if you add it to the toolbar. The text only keeps the tags that you list. You choose the values when you [render the text](#rendering-the-text).

## Writing together

You may let several people write in the same editor at once using the `collaborative` method:

```rs title="src/admin/resources/products.rs"
RichEditor::new(Product::description).collaborative(),
```

What they type is a shared draft. The record only changes when someone saves the form.

You need two things first: a table for the drafts, which you add using `collaboration_drafts`, and a live connection between the browsers. The [collaboration page](../panels/collaboration.md#collaborative-editing) shows how to set up both. Writing together works on the edit page, and not inside a repeater.

## Adding TipTap extensions

You may add features to the editor with a [TipTap](https://tiptap.dev) extension. List the HTML and the nodes that it writes, or the server removes them when someone saves the form:

```rs title="src/admin/resources/products.rs"
use halogen::form::*;

use crate::models::Product;

/// Boxed notes in a description, such as "Ships in two weeks".
pub struct Callouts;

impl RichEditorExtension for Callouts {
    const NAME: &'static str = "callouts";
    const ELEMENTS: &'static [(&'static str, &'static [&'static str])] =
        &[("aside", &["data-tone"])];
    const NODES: &'static [(&'static str, &'static [&'static str])] =
        &[("callout", &["tone"])];
}

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([RichEditor::new(Product::description).extension::<Callouts>()])
}
```

`ELEMENTS` lists each HTML element with its attributes. `NODES` lists the JSON nodes, and `MARKS` lists the marks.

Then register the extension under the same name in your panel's [asset module](../customization/custom-components.md). The file you load exports a list of TipTap extensions as its default:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenEditorExtensions } from '@halogenhq/core/registry';

registerHalogenEditorExtensions('callouts', () => import('./halogen/callouts'));
```

If the name isn't registered, the editor works without the extension and logs an error in the browser's console.

## Rendering the text

To show the text on your site or in an email, pass it to `rich_content::render` and call `to_html`.

If the text has merge tags, fill them in using `merge_tags_with`. Your function receives each tag as a variant of your enum and returns its text:

```rs title="src/mail/order_email.rs"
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
async fn message(
    text: &str,
    customer: &Customer,
    order: &Order,
) -> laravel::Result<Html> {
    let first_name = customer
        .name
        .split(' ')
        .next()
        .unwrap_or_default()
        .to_owned();
    rich_content::render(text)
        .merge_tags_with(move |tag: CustomerTag| match tag {
            CustomerTag::FirstName => first_name.clone(),
            CustomerTag::OrderNumber => order.number.clone(),
        })
        .to_html()
        .await
}
```

The renderer checks the HTML again before it returns it, and escapes the text of each tag. A tag without a value shows its name in braces. 

A tag may also stand for HTML of your own, such as a table of the items in an order. Return it as `Html`. If some tags are text, return a `MergeTagValue` for each:

```rs title="src/mail/order_items.rs"
use halogen::rich_content::{self, MergeTagValue};
use laravel::view::Html;
use serde::Deserialize;

use crate::models::Order;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderTag {
    OrderNumber,
    Items,
}

/// The email's message, with the order's `items` as a view renders them.
pub fn message(text: &str, order: &Order, items: &Html) -> laravel::Result<Html> {
    rich_content::render(text)
        .merge_tags_with(|tag: OrderTag| match tag {
            OrderTag::OrderNumber => MergeTagValue::from(&order.number),
            OrderTag::Items => MergeTagValue::from(items.clone()),
        })
        .to_html_sync()
}
```

The renderer doesn't check or escape this HTML, so escape what you put in it, as a view does.

Use `to_html_sync` where your code can't wait, such as in the `build` method of a `Mailable`. It returns an error if a custom block reads the database, or if an image needs a signed URL from its disk. Call `to_html` for those.

Give the renderer the same options as the editor that wrote the text, such as its blocks, colors and disk. It leaves out anything it doesn't know:

```rs title="src/storefront/description.rs"
/// The description's HTML, for the product's page on the store.
pub async fn description(product: &Product) -> laravel::Result<Html> {
    rich_content::render(&product.description)
        .custom_block::<ProductCard>()
        .text_colors([TextColor::new("brand", "Brand", "#3654d5").dark("#9aaef5")])
        .link_protocols(["sms"])
        .extension::<Callouts>()
        .file_attachments_disk("s3")
        .file_attachments_visibility(FileVisibility::Public)
        .to_html()
        .await
}
```

Each link has `rel="noopener noreferrer"`, and search engines follow it. If people outside your team write the text, replace that with `rel="ugc noopener noreferrer"` before you show it, which [tells Google](https://developers.google.com/search/docs/crawling-indexing/qualify-outbound-links) that your users added the link.

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) may show the HTML.

## Available methods

A rich editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `RichEditor::new` | Edit formatted text. |
| Toolbar | `toolbar_buttons` | Choose the buttons. |
| Fewer buttons | `without_toolbar_buttons` | Remove buttons from the toolbar. |
| Menu | `ToolbarButtonGroup::new`, `icon`, `textual_buttons` | Group buttons under one menu. |
| Floating toolbar | `floating_toolbars` | Show buttons beside the cursor. |
| Scrolling toolbar | `without_sticky_toolbar` | Let the toolbar scroll away. |
| Height | `min_height`, `max_height` | Set where the editor starts and stops growing. |
| Length | `max_length`, `min_length` | Limit the characters of the text. |
| Colors | `text_colors`, `TextColor::new`, `dark`, `TextColor::defaults` | Choose the text colors. |
| Links | `link_protocols` | Allow other kinds of link. |
| Image types | `file_attachments_accepted_file_types` | Limit the types of image. |
| Image size | `file_attachments_max_size` | Limit the size in kilobytes. |
| Image storage | `file_attachments_disk`, `file_attachments_directory` | Choose the disk and folder. |
| Image URLs | `file_attachments_visibility` | Use public or signed URLs. |
| Resizing | `resizable_images` | Let the user resize images. |
| Deleted records | `without_deleting_files_with_record` | Keep images after their record. |
| Custom blocks | `custom_block`, `CustomBlock` | Insert blocks of your own. |
| Mentions | `mentions`, `Mentions::new`, `searchable_columns`, `scope`, `query_with` | Mention records with `@`. |
| Merge tags | `merge_tags` | Insert values to fill in later. |
| Collaboration | `collaborative` | Write together. |
| Extension | `extension`, `RichEditorExtension` | Add a TipTap extension. |
| Rendering | `rich_content::render`, `to_html`, `to_html_sync` | Turn stored text into HTML. |
| Tag values | `merge_tags_with`, `MergeTagValue` | Fill in the merge tags. |
