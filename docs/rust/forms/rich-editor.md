---
title: RichEditor
description: Edit HTML or TipTap JSON with a configurable toolbar.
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

Use `RichEditor` for a product description that includes headings, lists and images. Decide whether the column should hold HTML or a TipTap JSON document before you choose the field’s storage settings.

## Usage

Import `RichEditor` and `RichEditorTool` from `halogen::form`. In `ProductResource::form`, bring the tool variants into scope and place the editor below the category select. The three groups handle inline formatting, headings and lists, and undo and redo.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in a rich text description, with bold text and a bulleted list under the editor’s toolbar."'}

**Binds to:** `String`, `serde_json::Value` or a nullable form of either type.

**Compiles only on:** columns implementing `RichContent`. Text columns hold HTML and JSON columns hold documents. Clearing a nullable or JSON field produces `null`. Clearing non-nullable text produces an empty string.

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

The server keeps supported formatting and safe links. It removes scripts, event handlers and unsafe URL schemes. JSON can nest up to 100 levels. Match the editor's extensions when [rendering stored content](#rich_contentrender).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Toolbar commands](#toolbar_buttons) | `toolbar_buttons` | groups of `RichEditorTool` or `ToolbarItem` | Group commands in display order. |
| [Removed commands](#without_toolbar_buttons) | `without_toolbar_buttons` | None | Exclude individual tools. |
| [Contextual commands](#floating_toolbars) | `floating_toolbars` | `(RichEditorNode, &[RichEditorTool])` pairs | Show commands for the active node. |
| [Scrolling toolbar](#without_sticky_toolbar) | `without_sticky_toolbar` | None | Let the toolbar scroll out of view. |
| [Allowed link schemes](#link_protocols) | `link_protocols` | URL schemes | Permit additional URL schemes. |
| [Text palette](#text_colors) | `text_colors` | `TextColor`s | Choose a named palette. |
| [Minimum editor height](#min_height) | `min_height` | a CSS length | Reserve space for short content. |
| [Maximum editor height](#max_height) | `max_height` | a CSS length | Limit growth. |
| [Attachment disk](#file_attachments_disk) | `file_attachments_disk` | a disk's name | Choose the storage disk. |
| [Attachment directory](#file_attachments_directory) | `file_attachments_directory` | `&str` | Group images under a directory. |
| [Attachment URLs](#file_attachments_visibility) | `file_attachments_visibility` | `FileVisibility` | Choose public or signed links. |
| [Attachment types](#file_attachments_accepted_file_types) | `file_attachments_accepted_file_types` | MIME types | Restrict image formats. |
| [Attachment size](#file_attachments_max_size) | `file_attachments_max_size` | `u32` | Limit each attachment. |
| [Images of a deleted record](#without_deleting_files_with_record) | `without_deleting_files_with_record` | None | Keep the images when their record is deleted. |
| [Image resizing](#resizable_images) | `resizable_images` | None | Keep image dimensions. |
| [Custom content blocks](#custom_block) | `custom_block` | a `CustomBlock` type | Insert typed content. |
| [Record mentions](#mentions) | `mentions` | `Mentions<R>` | Mention a record. |
| [Merge placeholders](#merge_tags) | `merge_tags` | `(tag, label)` pairs | Insert a placeholder. |
| [Editor extensions](#extension) | `extension` | a `RichEditorExtension` type | Load TipTap extensions and keep what they write. |
| [Shared editing](#collaborative) | `collaborative` | None | Share a draft. |

See [Field basics](field-basics.md) for labels and layout and [Validation rules](validation-rules.md) for field constraints.

## Toolbar

The renderer loads the editor on first use. The default toolbar offers common marks, links, H2 and H3, alignment, quotes, code blocks, lists, attachments and history controls. You can also offer headings through H6, tables, grids up to 12 columns, details and custom content. Tools that don't fit move into an overflow menu.

### Toolbar commands [#toolbar_buttons]

`RichEditor::toolbar_buttons` takes groups in order. To shorten the product toolbar, keep bold, italic and link commands together and put the two list commands in a second group.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/3]{meta='title="src/admin/resources/products.rs"'}

[`RichEditor::toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.toolbar_buttons)

### Toolbar dropdowns [#toolbarbuttongroup]

Use `ToolbarItem` to mix buttons and menus. `ToolbarButtonGroup` puts H2 and H3 under **Heading**. `textual_buttons` shows their labels. The active tool supplies the icon unless you override it with `icon`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/4]{meta='preview="A Description rich editor over the Aria headphones’ text, its toolbar holding Bold, Italic and a heading dropdown."'}

[`ToolbarButtonGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToolbarButtonGroup.html)

### Removed commands [#without_toolbar_buttons]

To keep most default tools, pass only the exclusions to `without_toolbar_buttons`. This product field removes subscript and superscript. The method also removes tools inside menus and drops empty menus.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/5]{meta='preview="A Description rich editor with the default toolbar, without subscript and superscript, over the Aria headphones’ text and bullet list."'}

[`without_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_toolbar_buttons)

### Contextual commands [#floating_toolbars]

`floating_toolbars` maps a `RichEditorNode` to tools near the cursor. In a table, the user can insert a row, delete one or toggle the header row. The innermost matching node takes precedence.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/6]{meta='title="src/admin/resources/products.rs"'}

[`floating_toolbars` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.floating_toolbars)

### Scrolling toolbar [#without_sticky_toolbar]

The toolbar stays in view while the editor is on screen. Use `without_sticky_toolbar` to let it scroll away with the text.

[`without_sticky_toolbar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_sticky_toolbar)

### Allowed link schemes [#link_protocols]

`link_protocols` adds schemes to `http`, `https`, `mailto` and `tel`. Invalid names and the schemes `javascript`, `vbscript`, `data`, `blob` and `file` stop boot.

[`link_protocols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.link_protocols)

## Text colors

The default palette has localized names for red, orange, amber, green, teal, blue, violet and pink. Each uses shade 600 in light mode and 400 in dark mode.

### Text palette [#text_colors]

Include `RichEditorTool::TextColor` so the editor retains colours. Supply one `TextColor` per choice. These entries give **Brand** and **Sale** separate light and dark colours. The content stores their keys. Invalid keys or CSS colours stop boot.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/7]{meta='title="src/admin/resources/products.rs"'}

[`TextColor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextColor.html)

[`text_colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.text_colors)

## Size

Use CSS lengths to fit the editor into its section.

### Minimum editor height [#min_height]

`min_height` reserves space even when the description is empty. The default is `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.min_height)

### Maximum editor height [#max_height]

The description below grows from `16rem` to `40rem`. After that, the text scrolls inside the editor.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/8]{meta='preview="A Description rich editor 16rem tall, with empty room under the Aria headphones’ text and bullet list."'}

[`max_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.max_height)

## Images

With attachments enabled, `data-id` holds a session upload token or an image path. The save accepts matching uploads and images the record already owns. Other IDs fail with `422`. Halogen deletes removed images after commit.

For a public product page, store description images on the public disk. This field lets the team resize JPEG, PNG and WebP images up to 4,096 KB.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/9]{meta='title="src/admin/resources/products.rs"'}

### Attachment disk [#file_attachments_disk]

`file_attachments_disk` names a disk in your filesystem configuration. Without it, images go to the default disk.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_disk)

### Attachment directory [#file_attachments_directory]

`file_attachments_directory` keeps the images for product descriptions together under `products/descriptions`.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_directory)

### Attachment URLs [#file_attachments_visibility]

`file_attachments_visibility` accepts `FileVisibility::Public` or `FileVisibility::Private`. The `public` disk normally gives public URLs. Private URLs expire after 30 minutes.

[`file_attachments_visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_visibility)

### Attachment types [#file_attachments_accepted_file_types]

`file_attachments_accepted_file_types` restricts uploads by MIME type. Halogen checks the file content. The defaults include GIF alongside the three formats above.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_accepted_file_types)

### Attachment size [#file_attachments_max_size]

Set `file_attachments_max_size` in units of 1,024 bytes. Each image has its own limit, which defaults to 12,288 units (12 MiB). The upload must also fit the server’s request limit.

[`file_attachments_max_size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.file_attachments_max_size)

### Images of a deleted record [#without_deleting_files_with_record]

The attached images go with their record once its delete for good commits, unless another record holds them, as [a file field's files](file-upload.md#without_deleting_files_with_record) do. `without_deleting_files_with_record` keeps them on their disk, such as when the application publishes the content elsewhere.

[`without_deleting_files_with_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.without_deleting_files_with_record)

### Image resizing [#resizable_images]

`resizable_images` adds handles. Resizing an image stores the chosen width and height in the content.

[`resizable_images` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.resizable_images)

## Blocks, mentions and tags

A block stores typed settings. A mention records a key and label at insertion. A merge tag leaves space for text you supply when displaying the document.

### Custom content blocks [#custom_block]

A product card can suggest another item in the catalogue. Derive `halogen::Input` and the serde traits on `ProductCard`. Its `CustomBlock` implementation supplies a stable ID, a package icon and the label of the menu and the modal, words or a catalog's key, which reads in the request's locale.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/10]{meta='title="src/admin/blocks/product_card.rs"'}

The async `form` queries active products in name order and builds a searchable select. `render` looks up the chosen ID and passes the name and price to the `blocks.product-card` view. A missing product gives empty HTML. Escape interpolated values in the view because Halogen trusts the returned HTML.

On the product description field, add the `CustomBlocks` tool and register `ProductCard`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/11]{meta='preview="A Description rich editor whose toolbar holds Bold, Italic, Link and an insert block menu, over the Aria headphones’ text."'}

The save drops unknown types and invalid configurations. Block forms exclude uniqueness rules, uploads, relationship fields and field abilities. Resource routes authorize insertion and previews. Action modals and schema pages have no block or mention routes.

[`CustomBlock` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/trait.CustomBlock.html)

[`custom_block` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.custom_block)

### Record mentions [#mentions]

In `Form<Order>`, attach `Mentions` from `halogen::rich_content` to `Order::notes`. Type `@` to search products by name or SKU. Choosing a result inserts its name and keeps the product key and insertion-time label.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/12]{meta='title="src/admin/resources/products.rs"'}

The product resource's scope and `view_any` control the search. A missing resource or denied listing gives `403`.

[`Mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/struct.Mentions.html)

[`mentions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.mentions)

### Merge placeholders [#merge_tags]

`OrderEmail` has a required subject and a rich message. `CustomerTag` derives `HasLabel` and `HasOptions`. Its two variants serialize to `first_name` and `order_number`, the string keys the editor needs for substitutions.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/13]{meta='preview="An empty order email form with a Subject input and a Message rich editor whose toolbar ends in a merge tags menu."'}

Type `{{` or open the merge tags menu to insert a placeholder. The save preserves declared tags and converts unknown ones to visible text.

[`merge_tags` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.merge_tags)

### Editor extensions [#extension]

`Callouts` implements `RichEditorExtension` for boxed notes. It allows the HTML element `aside` with `data-tone` and the JSON node `callout` with `tone`. The product form adds the extension to `Product::description`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/14]{meta='title="src/admin/resources/products.rs"'}

The browser's half is a list of TipTap extensions. Register their lazy loader under `NAME` with `registerHalogenEditorExtensions` in an [asset module](../../extending/asset-modules.md). Import `@tiptap/core` there and leave it out of the module's build, since [every renderer shares its copy](../../shared/renderer-contract.md#the-import-map). Add the same extension when rendering. URL attributes still follow the link restrictions.

[`RichEditorExtension` on docs.rs](https://docs.rs/halogen/latest/halogen/form/trait.RichEditorExtension.html)

[`extension` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.extension)

## Writing together

[Collaborative editing](../../panels/collaboration.md#collaborative-editing) shares a draft for one record and field. The team still saves the resource to publish the content, with the usual version check.

### Shared editing [#collaborative]

Add `collaborative` to the description. With Reverb and draft storage configured, users with update and field access can join the Yjs draft.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/15]{meta='title="src/admin/resources/products.rs"'}

A denied join, missing broadcasting or placement in a repeater or builder leaves an ordinary editor.

[`collaborative` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.RichEditor.html#method.collaborative)

## Rendering stored content [#rich_contentrender]

Pass HTML, JSON or nullable content to `rich_content::render`. Configure the editor's blocks, extensions, link schemes and palette. Undeclared blocks drop out. Supply the attachment disk when the content holds image paths without URLs.

The async `message` function takes `&str`, `&Customer` and `&Order`. It extracts the first name, resolves both tags through `merge_tags_with` and awaits `to_html` for a `laravel::Result<Html>`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/16]{meta='title="src/store/emails.rs"'}

The renderer escapes replacement text. Unresolved placeholders remain visible.

[`rich_content::render` on docs.rs](https://docs.rs/halogen/latest/halogen/rich_content/fn.render.html)

## Testing

This [test](../testing/forms.md) updates a product by slug as an admin. It sends a paragraph followed by a script, checks the Edit redirect and asserts that only the paragraph remains in the database.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/rich_editor.rs#forms/rich-editor/17]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
