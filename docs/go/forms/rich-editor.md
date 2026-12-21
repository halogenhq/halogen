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

Use `RichEditor` for a product description that holds headings, lists and images. Decide whether the column holds HTML or a TipTap JSON document before you choose its field's type.

## Usage

`form.NewRichEditor` takes a pointer to a field of the model that the resource's form function receives. Shop's product form ends in the description, below the category select, with three groups of tools: inline formatting, headings and lists, then undo and redo:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/products.go#forms/rich-editor/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` or `*string` field, which holds HTML, or a `db.JSON[map[string]any]` or `*db.JSON[map[string]any]` field, which holds TipTap's JSON document. An empty editor writes `null` to a pointer field. It writes an empty text to a `string` field and an empty document to a `db.JSON[map[string]any]` field.

**Checked at boot:** a field of any other type.

<details>
<summary>An editor over the product's price</summary>

For Shop's products with `form.NewRichEditor(&p.Price)` as the form's first component, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the price editor writes HTML or a JSON document, which its column, of type numeric.Decimal, can't hold: use a string or a db.JSON[map[string]any]
```

</details>

### What a save keeps

The server sanitizes every save against what the editor writes, whatever the browser sends. It keeps the supported formatting and safe links, and drops scripts, event handlers such as `onerror` and links with unsafe schemes such as `javascript:`. A JSON document keeps nodes up to 100 levels deep. A page that shows the content renders it with the same settings, as [Rendering stored content](#rich_contentrender) describes.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Toolbar commands](#toolbar_buttons) | `ToolbarButtons`, `ToolbarItems` | Groups of `schema.RichEditorTool`, or of `form.ToolbarItem` | Groups the commands in display order. |
| [Removed commands](#without_toolbar_buttons) | `WithoutToolbarButtons` | `schema.RichEditorTool` values | Takes tools off the toolbar and out of its menus. |
| [Contextual commands](#floating_toolbars) | `FloatingToolbar` | A `form.RichEditorNode` and its tools | Shows commands beside the cursor in a node. |
| [Scrolling toolbar](#without_sticky_toolbar) | `WithoutStickyToolbar` | None | Lets the toolbar scroll out of view. |
| [Allowed link schemes](#link_protocols) | `LinkProtocols` | URL schemes | Lets links take more schemes. |
| [Text palette](#text_colors) | `TextColors` | `*richcontent.TextColor` values | Sets the text color tool's colors. |
| [Minimum editor height](#min_height) | `MinHeight` | A CSS length | Reserves space for short content. |
| [Maximum editor height](#max_height) | `MaxHeight` | A CSS length | Caps the editor's height. |
| [Attachment disk](#file_attachments_disk) | `FileAttachmentsDisk` | A disk's name | Stores images on the disk. |
| [Attachment directory](#file_attachments_directory) | `FileAttachmentsDirectory` | `string` | Stores images under a directory. |
| [Attachment URLs](#file_attachments_visibility) | `FileAttachmentsVisibility` | `schema.FileVisibility` | Chooses public or signed URLs. |
| [Attachment types](#file_attachments_accepted_file_types) | `FileAttachmentsAcceptedFileTypes` | MIME types | Restricts image formats. |
| [Attachment size](#file_attachments_max_size) | `FileAttachmentsMaxSize` | `int` | Limits each image in kilobytes. |
| [Images of a deleted record](#without_deleting_files_with_record) | `WithoutDeletingFilesWithRecord` | None | Keeps the images when their record is deleted. |
| [Image resizing](#resizable_images) | `ResizableImages` | None | Lets the user resize images. |
| [Custom content blocks](#custom_block) | `CustomBlock` | A `richcontent.Block`, such as a `*form.CustomBlock[C]` | Inserts typed content. |
| [Record mentions](#mentions) | `Mentions[R]` | A title column and the searched columns | Mentions a record of `R`. |
| [Merge placeholders](#merge_tags) | `MergeTags` | `form.Option` values | Inserts placeholders. |
| [Editor extensions](#extension) | `Extension` | A `richcontent.Extension` | Loads TipTap extensions and keeps what they write. |
| [Shared editing](#collaborative) | `Collaborative` | None | Shares a draft between editors. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`, and [Validation rules](validation-rules.md) the constraints that a field adds.

## Toolbar

The renderer loads the editor the first time a form shows one. The default toolbar offers bold, italic, underline, strike, subscript, superscript and links, then H2 and H3, alignment, quotes, code blocks, lists, image attachments, and undo and redo. You can also offer headings from H1 to H6, tables, grids of up to 12 columns, details and custom blocks. The tools that don't fit move into an overflow menu.

### Toolbar commands [#toolbar_buttons]

`ToolbarButtons` takes the toolbar's groups, each a `[]schema.RichEditorTool`, in the order the toolbar shows them. To shorten the product toolbar, keep bold, italic and links together and put the two lists in a second group:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/3]{meta='title="admin/products.go"'}

[`RichEditor.ToolbarButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.ToolbarButtons)

### Toolbar dropdowns [#toolbarbuttongroup]

`ToolbarItems` takes groups that mix buttons and menus: `form.Tool` wraps a button, and `form.NewToolbarButtonGroup` names a menu and its tools. Here H2 and H3 sit under **Heading**, and `TextualButtons` lists them by their labels. The menu's trigger shows the icon of the tool that is on where the cursor is, unless `Icon` fixes one:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/4]{meta='title="admin/products.go"'}

[`ToolbarButtonGroup` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#ToolbarButtonGroup)

### Removed commands [#without_toolbar_buttons]

To keep most of the default tools, pass only the exclusions to `WithoutToolbarButtons`. This description drops subscript and superscript. The setter also takes tools out of menus, and drops a group or a menu that holds nothing else:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/5]{meta='title="admin/products.go"'}

[`RichEditor.WithoutToolbarButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.WithoutToolbarButtons)

### Contextual commands [#floating_toolbars]

`FloatingToolbar` shows tools beside the cursor while it is in a node of a `form.RichEditorNode` kind. In a table, the user can add a row, delete one or toggle the header row. Where nodes nest, as a table in a grid, the innermost node's toolbar shows:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/6]{meta='title="admin/products.go"'}

[`RichEditor.FloatingToolbar` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FloatingToolbar)

### Scrolling toolbar [#without_sticky_toolbar]

The toolbar stays at the top of the view while the editor is on screen. `WithoutStickyToolbar` lets it scroll away with the text.

[`RichEditor.WithoutStickyToolbar` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.WithoutStickyToolbar)

### Allowed link schemes [#link_protocols]

`LinkProtocols` adds schemes to `http`, `https`, `mailto` and `tel`, as in `LinkProtocols("ftp")`. A name that isn't a URL scheme, and the schemes `javascript`, `vbscript`, `data`, `blob` and `file`, fail the boot.

[`RichEditor.LinkProtocols` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.LinkProtocols)

## Text colors

The default palette holds red, orange, amber, green, teal, blue, violet and pink, which the panel names in the user's language. Each uses its 600 shade in light mode and its 400 shade in dark mode.

### Text palette [#text_colors]

Put `schema.RichEditorToolTextColor` on the toolbar, or the editor keeps no colors at all. `TextColors` replaces the palette with one `richcontent.NewTextColor` for each choice: its key, its label and its CSS color, and `Dark` for dark mode. These give **Brand** and **Sale** colors of their own in each mode. The content stores their keys, and a save drops any other. A key that isn't made of ASCII letters, digits, `-` and `_`, or a CSS color that is empty or holds `;`, braces, angle brackets or quotes, fails the boot:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/7]{meta='title="admin/products.go"'}

[`richcontent.NewTextColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/richcontent#NewTextColor)

[`RichEditor.TextColors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.TextColors)

## Size

These options take CSS lengths, such as `"16rem"`, to fit the editor into its section. An empty value, or one that could end the CSS declaration, such as `"8rem; color: red"`, fails the boot.

### Minimum editor height [#min_height]

`MinHeight` reserves space even while the description is empty. Without it, the editor starts `10rem` tall.

[`RichEditor.MinHeight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.MinHeight)

### Maximum editor height [#max_height]

The description below grows from `16rem` to `40rem`. Past that, the text scrolls inside the editor:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/8]{meta='title="admin/products.go"'}

[`RichEditor.MaxHeight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.MaxHeight)

## Images

With `schema.RichEditorToolAttachFiles` on the toolbar, each image uploads through the panel's upload route, as a [FileUpload](file-upload.md)'s files do, and its `data-id` holds the upload's token. A save accepts a token that this session uploaded for the field, or the path of an image that the record already holds. Any other `data-id` fails the save with `422`. Once the save commits, the stored images that the saved content leaves out are deleted.

For a public product page, store the description's images on the public disk. This field takes JPEG, PNG and WebP images of up to 4,096 KB, which the team can resize:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/9]{meta='title="admin/products.go"'}

### Attachment disk [#file_attachments_disk]

`FileAttachmentsDisk` names a disk of your filesystem configuration. Without it, images go to the default disk.

[`RichEditor.FileAttachmentsDisk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FileAttachmentsDisk)

### Attachment directory [#file_attachments_directory]

`FileAttachmentsDirectory` keeps the images of the products' descriptions together under `products/descriptions`. Without it, they go at the disk's root.

[`RichEditor.FileAttachmentsDirectory` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FileAttachmentsDirectory)

### Attachment URLs [#file_attachments_visibility]

`FileAttachmentsVisibility` takes `schema.FileVisibilityPublic` or `schema.FileVisibilityPrivate`. The disk named `public` gives public URLs, which the content keeps, and any other disk signed URLs, unless the setter says otherwise. A signed URL expires after 30 minutes.

[`RichEditor.FileAttachmentsVisibility` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FileAttachmentsVisibility)

### Attachment types [#file_attachments_accepted_file_types]

`FileAttachmentsAcceptedFileTypes` takes only images of the MIME types it lists, which the upload checks from the file's content rather than its name. The default adds GIF to the three formats above.

[`RichEditor.FileAttachmentsAcceptedFileTypes` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FileAttachmentsAcceptedFileTypes)

### Attachment size [#file_attachments_max_size]

Set `FileAttachmentsMaxSize` in units of 1,024 bytes. Each image has its own limit, which defaults to 12,288 units (12 MiB). The upload must also fit the server's request limit.

[`RichEditor.FileAttachmentsMaxSize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.FileAttachmentsMaxSize)

### Images of a deleted record [#without_deleting_files_with_record]

The attached images go with their record once its delete for good commits, unless another record holds them, as [a file field's files](file-upload.md#without_deleting_files_with_record) do. `WithoutDeletingFilesWithRecord` keeps them on their disk, such as when the application publishes the content elsewhere.

[`RichEditor.WithoutDeletingFilesWithRecord` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.WithoutDeletingFilesWithRecord)

### Image resizing [#resizable_images]

`ResizableImages` adds handles to each image. Resizing one stores its width and height in the content.

[`RichEditor.ResizableImages` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.ResizableImages)

## Blocks, mentions and tags

A block stores typed settings. A mention stores a record's key and its label at the time. A merge tag leaves room for text that you supply when you render the content.

### Custom content blocks [#custom_block]

A product card suggests another item of the catalog. `ProductCard` is the block's config, which the content stores as JSON. `form.NewCustomBlock` gives it a stable ID, a label, words or a catalog's `i18n.Label`, which reads in the request's locale, and the function that builds its form for each request, and `Icon` shows a package beside it in the menu:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/product_card.go#forms/rich-editor/10]{meta='title="admin/product_card.go"'}

The form queries the active products in name order and offers them in a searchable select. `RenderFunc` finds the chosen product and passes its name and price to the `blocks.product-card` view. A deleted product renders nothing. The panel trusts the HTML that the function returns, so escape what the config holds, as a view does. `PreviewFunc` gives the editor a preview of its own, in place of the rendered HTML.

On the description, add `schema.RichEditorToolCustomBlocks` to the toolbar and declare the block:

::include[../../../go/examples/shop/docs/forms/rich-editor/blocks/description.go#forms/rich-editor/11]{meta='title="admin/products.go"'}

A save drops a block of a type that the editor doesn't declare, and a config that doesn't decode into the block's type. A block's form takes a form's own fields: an upload, a select of a model's records, a field that follows another and a field policy fail its modal. The resource's routes serve the block's form and previews to a user who may list or create its records and who sees the field. Action modals and schema pages have no routes for blocks or mentions.

[`form.CustomBlock` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CustomBlock)

[`RichEditor.CustomBlock` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.CustomBlock)

### Record mentions [#mentions]

`Mentions[models.Product]` lets the team mention a product in an order's notes. Typing `@` searches the products' names and SKUs, the columns after the title column. Choosing one inserts its name, and the content keeps the product's key and that label:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/12]{meta='title="admin/orders.go"'}

The search returns the first 50 matches within the scope of the panel's product resource. A panel without that resource, or a user whom its policy denies `ViewAny`, gets a `403`.

[`RichEditor.Mentions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.Mentions)

### Merge placeholders [#merge_tags]

`OrderEmailFields` lays out an action's modal: a required subject and a rich message. `CustomerTags` declares two tags, each a `form.Option` of the name that the content stores and the label that the editor shows, words or a catalog's `i18n.Label`, which reads in the request's locale:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/order_email.go#forms/rich-editor/13]{meta='title="admin/order_email.go"'}

Type `{{` or open the merge tags menu to insert a placeholder. A save keeps the tags that the editor declares. An undeclared tag stays as its visible text in HTML, and drops out of a JSON document.

[`RichEditor.MergeTags` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.MergeTags)

### Editor extensions [#extension]

`Callouts` is a `richcontent.Extension` for boxed notes. It keeps the HTML element `aside` with `data-tone` and the JSON node `callout` with `tone`, and the product form adds it to the description. An extension without a `Name` fails the boot:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/callouts.go#forms/rich-editor/14]{meta='title="admin/callouts.go"'}

The browser's half is a list of TipTap extensions. Register their lazy loader under the same name with `registerHalogenEditorExtensions` in an [asset module](../../extending/asset-modules.md). Import `@tiptap/core` there and leave it out of the module's build, since [every renderer shares its copy](../../shared/renderer-contract.md#the-import-map). Give the same extension to the renderer that shows the content. A URL attribute, such as `href`, keeps only the URLs that the editor's links take.

[`richcontent.Extension` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/richcontent#Extension)

[`RichEditor.Extension` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.Extension)

## Writing together

[Collaborative editing](../../panels/collaboration.md#collaborative-editing) shares one draft for each record and field. The team still saves the resource to publish the content, through the usual validation and version check.

### Shared editing [#collaborative]

Add `Collaborative` to the description. With broadcasting set up and the panel's `CollaborationDrafts`, the users who may update the record and write the field join its draft:

::include[../../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/15]{meta='title="admin/products.go"'}

A collaborative editor in a panel without `CollaborationDrafts` fails the boot. A user whom the record's policy, its form lock or the field's conditions refuse gets a `403` from the draft's routes.

[`RichEditor.Collaborative` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#RichEditor.Collaborative)

## Rendering stored content [#rich_contentrender]

`richcontent.NewRenderer` turns stored content into the HTML that a page shows: `HTML` takes stored HTML, and `Document` a stored JSON document. It sanitizes the content first. Give it the editor's custom blocks, extensions, link schemes, palette and attachment settings with its setters of the same names. A block that it doesn't declare drops out, and a mention shows as `@` and its label.

An image that the content stores without a URL, as a private disk's, takes one of `FileAttachmentsDisk`, or of the default disk: a signed URL that lasts 30 minutes, or a public one on the disk named `public` or with `FileAttachmentsVisibility(schema.FileVisibilityPublic)`. An image that has a URL keeps it.

`Message` fills in an order email for a customer. It takes the customer's first name, and `MergeTagsFunc` returns each tag's value by its name:

::include[../../../go/examples/shop/docs/forms/rich-editor/emails/order_email.go#forms/rich-editor/16]{meta='title="emails/order_email.go"'}

The renderer escapes each value. A tag that the function doesn't know shows as `{{ name }}`.

[`richcontent.Renderer` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/richcontent#Renderer)

## Testing

This [test](../testing/forms.md) updates a product as an admin from what its Edit page submits, with a paragraph followed by a script as its description. It checks the redirect to the Edit page and that only the paragraph reached the database:

::include[../../../go/examples/shop/docs/forms/rich-editor/tests/products_test.go#forms/rich-editor/17]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Write rich text together](../../panels/collaboration.md#collaborative-editing)
- Testing: [Test forms](../testing/forms.md)
