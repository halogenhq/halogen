---
title: Rich Editor
description: Let your team format text with headings, lists, links and images, and render it on your site.
---

## Introduction

A rich editor lets your team format text as they would in a word processor. You may add it for a :rust[text column]:go[string field]:php[text column]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/1]{meta='title="src/admin/resources/products.rs" preview="A Description editor holding a sentence with bold words and a list, under a toolbar of formatting buttons."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/resource.go#forms/rich-editor/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/RichEditor/ProductResource.php#forms/rich-editor/1]{meta='title="app/Admin/ProductResource.php"'}

The column holds HTML. When someone saves the form, the server keeps only the formatting that the editor can write, and removes the rest. Content that nobody changed stays as it is stored. :rust[An empty editor saves null, or an empty string if the column can't be null.]:go[An empty editor saves null, or an empty string if the column can't be null.]:php[An empty editor saves an empty string, or null if you call `nullable` on the field.]

You may store a JSON document instead of HTML. :rust[Give the column the type `serde_json::Value`, or an `Option` of one.]:go[Give the field the type `db.JSON[map[string]any]`, or a pointer to one.]:php[Cast the column to `array` in your model.] The document has the format of TipTap, the library that the editor is built on.

If your team prefers to write Markdown, use a [Markdown editor](markdown-editor.md). For text without formatting, use a [textarea](textarea.md).

Like every field, a rich editor has methods for its [label, help and required mark](fields.md).

## Customizing the toolbar

You may choose the buttons using the :rust[`toolbar_buttons`]:go[`ToolbarButtons`]:php[`toolbarButtons`] method. Each list is a group, and a line separates it from the next:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/3]{meta='title="src/admin/resources/products.rs" preview="An editor with five buttons, for bold, italic, links and two kinds of list."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/3]{meta='title="app/Admin/ProductResource.php"'}

On a narrow screen, the buttons that don't fit move into a menu at the end of the toolbar. When someone points at a button, they see its name and its keyboard shortcut.

### Available buttons

This table lists the buttons and says which ones the toolbar has by default. The names are those of :rust[`RichEditorTool`, such as `RichEditorTool::Bold`]:go[the `schema.RichEditorTool` constants, such as `schema.RichEditorToolBold`]:php[`RichEditorTool`, such as `RichEditorTool::Bold`]:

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

To keep the default toolbar without a few buttons, use :rust[`without_toolbar_buttons`]:go[`WithoutToolbarButtons`]:php[`withoutToolbarButtons`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/5]{meta='title="src/admin/resources/products.rs" preview="The default toolbar without the subscript and superscript buttons."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/5]{meta='title="app/Admin/ProductResource.php"'}

This also removes the buttons from any menu that holds them.

### Grouping buttons in a menu

You may put several buttons under one menu using :rust[`ToolbarButtonGroup::new`. Convert each item with `into`, so buttons and menus may share a list:]:go[`form.NewToolbarButtonGroup`. Pass the groups to `ToolbarItems`, and wrap each plain button in `form.Tool`:]:php[`ToolbarButtonGroup::make`. Buttons and menus may share a list:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/4]{meta='title="src/admin/resources/products.rs" preview="An editor with an open Heading menu that lists Heading 2 and Heading 3, beside an alignment menu."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/4]{meta='title="app/Admin/ProductResource.php"'}

By default, a menu shows its buttons as icons. The :rust[`textual_buttons`]:go[`TextualButtons`]:php[`textualButtons`] method adds their names, as in the heading menu above.

The menu itself shows the icon of the button that is active in the text. You may choose an icon that stays the same using the :rust[`icon`]:go[`Icon`]:php[`icon`] method.

### Showing tools beside the text

A floating toolbar appears next to the text while the cursor is in a certain place, such as a table. You may add one using :rust[`floating_toolbars`]:go[`FloatingToolbar`]:php[`floatingToolbar`]. In this example, your team inserts a table from the main toolbar, then changes its rows from the floating one:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/6]{meta='title="src/admin/resources/products.rs" preview="A table of product features, with a floating toolbar of three buttons above the cell that holds the cursor."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/6]{meta='title="app/Admin/ProductResource.php"'}

:rust[List every floating toolbar in one call, since a second call replaces the first.]:go[Call the method again for each place.]:php[Call the method once for each place, with all of its buttons.]

A place is a value such as :rust[`RichEditorNode::Paragraph`]:go[`form.RichEditorNodeParagraph`]:php[`RichEditorNode::Paragraph`]. You may also choose `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` or `Grid`. If the cursor is in two of them, the innermost one shows its toolbar.

### Letting the toolbar scroll away

By default, the toolbar stays in view while your team scrolls through a long text. You may turn this off using :rust[`without_sticky_toolbar`]:go[`WithoutStickyToolbar`]:php[`withoutStickyToolbar`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/without-sticky-toolbar]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/without-sticky-toolbar]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/without-sticky-toolbar]{meta='title="app/Admin/ProductResource.php"'}

## Setting the height

By default, the editor is 10rem tall and grows with its text. You may choose the height it starts at and the height it stops at using :rust[`min_height` and `max_height`]:go[`MinHeight` and `MaxHeight`]:php[`minHeight` and `maxHeight`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/8]{meta='title="src/admin/resources/products.rs" preview="An editor with room for more text under a short description."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/8]{meta='title="app/Admin/ProductResource.php"'}

Longer text scrolls inside the editor. Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit the characters of the text using :rust[`max_length`]:go[`MaxLength`]:php[`maxLength`], and ask for a few of them using :rust[`min_length`]:go[`MinLength`]:php[`minLength`]. Show [the count](fields.md#counting-characters) below the editor, so that your team sees what's left:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/max-length]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/max-length]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/max-length]{meta='title="app/Admin/ProductResource.php"'}

Only the text counts, the captions of images included. Formatting, links, images and line ends don't, and a mention counts as the name it shows. The editor lets someone write past the limit, where the count turns red, and the save asks for a shorter text.

## Choosing the text colors

By default, the `TextColor` button offers eight colors. You may offer your own using the :rust[`text_colors`]:go[`TextColors`]:php[`textColors`] method. The button isn't in the default toolbar, so add it too:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/7]{meta='title="src/admin/resources/products.rs" preview="An open color menu offering the default color, Brand and Sale, over a description with colored words."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/7]{meta='title="app/Admin/ProductResource.php"'}

Each color has a name, a label and a CSS color. :rust[The `dark` method sets the color for dark mode. Without it, both modes use the same one.]:go[The `Dark` method sets the color for dark mode. Without it, both modes use the same one.]:php[The third argument is the color for dark mode, and the `label` method sets the label.]

The text stores the name, so you may change the color later. If you remove a color from the list, the text loses it the next time someone saves. A name may hold letters, digits, hyphens and underscores.

To keep the default colors and add your own, start from :rust[`TextColor::defaults()`]:go[`richcontent.DefaultTextColors()`]:php[`TextColor::defaults()`].

## Allowing other links

By default, a link may start with `http`, `https`, `mailto` or `tel`. You may allow others using the :rust[`link_protocols`]:go[`LinkProtocols`]:php[`linkProtocols`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/link-protocols]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/link-protocols]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/link-protocols]{meta='title="app/Admin/ProductResource.php"'}

You can't allow a protocol that may run code or hold a file, such as `javascript` or `data`. If you list one, the panel doesn't start.

## Adding images

Your team may add an image with the `AttachFiles` button, paste it into the text or drop it where it goes. By default, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. If you leave the button out of the toolbar, the editor takes no images.

You may choose the types using :rust[`file_attachments_accepted_file_types`]:go[`FileAttachmentsAcceptedFileTypes`]:php[`fileAttachmentsAcceptedFileTypes`] and the largest size using :rust[`file_attachments_max_size`]:go[`FileAttachmentsMaxSize`]:php[`fileAttachmentsMaxSize`]. The size is a number of kilobytes, each of 1,024 bytes:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/attachment-limits]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/attachment-limits]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/attachment-limits]{meta='title="app/Admin/ProductResource.php"'}

:::rust
The upload also has to fit your server's own limit. In Laravel, this is 16 MB unless you raise it with `LimitUploads`.
:::

:::go
The upload also has to fit your server's own limit on the size of a request.
:::

:::php
The upload also has to fit PHP's own limits, `upload_max_filesize` and `post_max_size`.
:::

### Choosing where images go

By default, images go to the root of your application's default disk. You may choose another disk using :rust[`file_attachments_disk`]:go[`FileAttachmentsDisk`]:php[`fileAttachmentsDisk`] and a folder using :rust[`file_attachments_directory`]:go[`FileAttachmentsDirectory`]:php[`fileAttachmentsDirectory`]. The :rust[`file_attachments_visibility`]:go[`FileAttachmentsVisibility`]:php[`fileAttachmentsVisibility`] method chooses between public and signed URLs:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/9]{meta='title="app/Admin/ProductResource.php"'}

By default, images are private, and the editor shows them with signed URLs that work for at least 30 minutes. :rust[If you choose the disk named `public`, they have public URLs.]:go[If you choose the disk named `public`, they have public URLs.]:php[If `config/filesystems.php` sets the disk's `visibility` to `public`, they have public URLs.] For any other public disk, set the visibility yourself, as above.

The text keeps the path of a private image, not its URL. Use Halogen to [render the text](#rendering-the-text), so each image gets a URL that works.

### Describing an image

When someone selects an image, a button lets them write its alternative text. A screen reader reads this text aloud, and a browser shows it if the image doesn't load.

An image that someone adds has an empty text, which tells a screen reader to skip it. That suits an image that is only a decoration. Your site receives the text in the `alt` attribute of the image.

### Captioning an image

When someone selects an image, the **Caption** button opens a line below it for words that every reader sees, such as who took the photo. They may format these words and link them. The down arrow moves from a selected image into its caption, Enter goes on below the image, and Backspace in an empty caption removes the caption alone.

A caption doesn't replace the alternative text, so write both for an image that says something. Your site receives the image and its caption in a `<figure>`, with the words in its `<figcaption>`. An image without a caption stays a plain `<img>`.

### Resizing images

You may let your team drag an image to another size using the :rust[`resizable_images`]:go[`ResizableImages`]:php[`resizableImages`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/resizable-images]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/resizable-images]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/resizable-images]{meta='title="app/Admin/ProductResource.php"'}

The image keeps its proportions, and the text stores its width and height.

### Removing images

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. If your site still needs them then, use :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`]:php[`withoutDeletingFilesWithRecord`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/without-deleting-files]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/without-deleting-files]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/without-deleting-files]{meta='title="app/Admin/ProductResource.php"'}

## Inserting custom blocks

You may let your team insert blocks of your own, such as a card that suggests another product. A block has a form for its values and a function that returns its HTML.

:::rust
Implement `CustomBlock` on a struct that holds the values. Derive `halogen::Input` on it, so the select can use `ProductCard::product_id`. The `label` method names the block in the menu, `form` returns its fields and `render` returns its HTML:
:::

:::go
Pass an ID, a label and the form to `form.NewCustomBlock`, then pass the function that returns the HTML to `RenderFunc`:
:::

:::php
Extend `CustomBlock` with a class that holds the values. The `id` and `label` methods name the block, `form` returns its fields and `render` returns its HTML:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/10]{meta='title="src/admin/blocks/product_card.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/product_card.go#forms/rich-editor/10]{meta='title="admin/product_card.go"'}

::include[../../php/examples/shop/docs/app/RichText/ProductCard.php#forms/rich-editor/10]{meta='title="app/Admin/Blocks/ProductCard.php"'}

The :rust[`icon`]:go[`Icon`]:php[`icon`] is optional. The form is built each time the window opens, so its options may come from the database.

The form can't upload files or choose records through a relationship. Its fields can't use :rust[`unique`]:go[`Unique`]:php[`unique`] or a [policy](../users/authorization.md). :go[They can't take their options from another field either.]:php[They can't take their options from another field or run `afterStateUpdated` either.]

:::warning
Halogen shows the block's HTML as you return it. Render it with a view, which escapes the values.
:::

Then add the block to the editor using :rust[`custom_block`]:go[`CustomBlock`]:php[`customBlocks`], and add the `CustomBlocks` button to the toolbar:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/11]{meta='title="src/admin/resources/products.rs" preview="An open Insert a block menu that offers Product card."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/cards.go#forms/rich-editor/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/11]{meta='title="app/Admin/ProductResource.php"'}

The text stores the block's ID and its values. If you remove a block from the editor, the text loses it the next time someone saves.

### Changing the preview

By default, a block looks the same in the editor as on your site. You may show something shorter in the editor using :rust[`preview`]:go[`PreviewFunc`]:php[`preview`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/block-preview]{meta='title="src/admin/blocks/product_card.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/blocks/description.go#forms/rich-editor/block-preview]{meta='title="admin/product_card.go"'}

::include[../../php/examples/shop/docs/app/RichText/Previewed/ProductCard.php#forms/rich-editor/block-preview]{meta='title="app/Admin/Blocks/ProductCard.php"'}

### Showing blocks on the View page

If the resource has an [infolist](../infolists/index.md), name the block on the [text entry](../infolists/text-entry.md) that shows the HTML using :rust[`custom_block`]:go[`CustomBlock`]:php[`customBlocks`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/block-entry]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/cards.go#forms/rich-editor/block-entry]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/block-entry]{meta='title="app/Admin/ProductResource.php"'}

The page shows the HTML that the block returns, as your site does. It leaves out a block that the entry doesn't name. Without an infolist, the View page shows the blocks of the editor as the editor previews them.

## Mentioning records

You may let your team mention a record by typing `@` and a few letters of its name. :rust[Pass the column to show to `Mentions::new`. The editor searches that column, unless you list the columns to search with `searchable_columns`:]:go[Pass the `Mentions` method a function that returns the field to show, and one that returns the fields to search. With `nil` for the second, the editor searches the field that it shows:]:php[Pass the model and the column to show to the `mentions` method. The editor searches that column, unless you list the columns to search after it:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/12]{meta='title="app/Admin/OrderResource.php"'}

The model needs a [resource](../resources/index.md) in the same panel. The editor only offers the records that this resource lets the user list, up to 50 at a time.

The text stores the record's key and the name it had at that moment. If the record is renamed later, the mention keeps the old name.

:::rust
You may offer only some of the records using `scope`. Your function receives the query:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/mentions-query]{meta='title="src/admin/resources/orders.rs"'}

:::rust
If the choice depends on the user, use `query_with`. Its function also receives the user.
:::

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in an email. Pass the names and labels to :rust[`merge_tags`]:go[`MergeTags`]:php[`mergeTags`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/13]{meta='title="src/admin/actions/email_customer.rs" preview="An open Insert a merge tag menu that offers First name and Order number."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/order_email.go#forms/rich-editor/13]{meta='title="admin/email_customer.go"'}

::include[../../php/examples/shop/docs/app/RichText/OrderEmail.php#forms/rich-editor/13]{meta='title="app/Admin/Actions/OrderEmail.php"'}

::include[../../php/examples/shop/docs/app/RichText/EmailCustomer.php#forms/rich-editor/13]{meta='title="app/Admin/Actions/EmailCustomer.php"'}

Your team types `{{` to insert a tag. They may also use the `MergeTags` button if you add it to the toolbar. The text only keeps the tags that you list. You choose the values when you [render the text](#rendering-the-text).

## Writing together

You may let several people write in the same editor at once using the :rust[`collaborative`]:go[`Collaborative`]:php[`collaborative`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/15]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/15]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/15]{meta='title="app/Admin/ProductResource.php"'}

What they type is a shared draft. The record only changes when someone saves the form.

You need two things first: a table for the drafts, which you add using :rust[`collaboration_drafts`]:go[`CollaborationDrafts`]:php[`collaborationDrafts`], and a live connection between the browsers. The [collaboration page](../panels/collaboration.md#collaborative-editing) shows how to set up both. Writing together works on the edit page, and not inside a repeater.

## Adding TipTap extensions

You may add features to the editor with a [TipTap](https://tiptap.dev) extension. List the HTML and the nodes that it writes, or the server removes them when someone saves the form:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/callouts.go#forms/rich-editor/14]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/rich-editor.php#forms/rich-editor/14]{meta='title="app/Admin/ProductResource.php"'}

:rust[`ELEMENTS` lists each HTML element with its attributes. `NODES` lists the JSON nodes, and `MARKS` lists the marks.]:go[`Elements` lists each HTML element with its attributes. `Nodes` lists the JSON nodes, and `Marks` lists the marks.]:php[`element` takes an HTML element with its attributes. `node` takes a JSON node, and `mark` takes a mark.]

Then register the extension under the same name in your panel's [asset module](../customization/custom-components.md). The file you load exports a list of TipTap extensions as its default:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenEditorExtensions } from '@halogenhq/core/registry';

registerHalogenEditorExtensions('callouts', () => import('./halogen/callouts'));
```

If the name isn't registered, the editor works without the extension and logs an error in the browser's console.

## Rendering the text

To show the text on your site or in an email, :rust[pass it to `rich_content::render` and call `to_html`]:go[create a renderer with `richcontent.NewRenderer` and pass the text to its `HTML` method]:php[create a renderer with `RichContentRenderer::make` and pass the text to its `toHtml` method].

If the text has merge tags, fill them in using :rust[`merge_tags_with`]:go[`MergeTagsFunc`]:php[`mergeTagsUsing`]. Your function receives :rust[each tag as a variant of your enum and returns its text]:go[the name of each tag and returns its text, or `false` if it has none]:php[the name of each tag and returns its text, or `null` if it has none]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/16]{meta='title="src/mail/order_email.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/emails/order_email.go#forms/rich-editor/16]{meta='title="emails/order_email.go"'}

::include[../../php/examples/shop/docs/mail/OrderMessage.php#forms/rich-editor/16]{meta='title="app/Mail/OrderMessage.php"'}

The renderer checks the HTML again before it returns it, and escapes the text of each tag. A tag without a value shows its name in braces. :go[For a JSON document, call `Document` instead of `HTML`.]:php[The method takes a JSON document too.]

A tag may also stand for HTML of your own, such as a table of the items in an order. :rust[Return it as `Html`. If some tags are text, return a `MergeTagValue` for each:]:go[Return it from `MergeTagsHTMLFunc`. `MergeTagsFunc` then fills in the other tags:]:php[Return an `Htmlable`, such as a view:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/html-merge-tag]{meta='title="src/mail/order_items.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/emails/order_items.go#forms/rich-editor/html-merge-tag]{meta='title="emails/order_items.go"'}

::include[../../php/examples/shop/docs/app/RichText/OrderItemsMessage.php#forms/rich-editor/html-merge-tag]{meta='title="app/Mail/OrderItemsMessage.php"'}

The renderer doesn't check or escape this HTML, so escape what you put in it, as a :rust[view]:go[template]:php[view] does.

:::rust
Use `to_html_sync` where your code can't wait, such as in the `build` method of a `Mailable`. It returns an error if a custom block reads the database, or if an image needs a signed URL from its disk. Call `to_html` for those.
:::

Give the renderer the same options as the editor that wrote the text, such as its blocks, colors and disk. It leaves out anything it doesn't know:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/render-options]{meta='title="src/storefront/description.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/storefront/description.go#forms/rich-editor/render-options]{meta='title="storefront/description.go"'}

::include[../../php/examples/shop/docs/app/RichText/Storefront.php#forms/rich-editor/render-options]{meta='title="app/Storefront.php"'}

Each link has `rel="noopener noreferrer"`, and search engines follow it. If people outside your team write the text, replace that with `rel="ugc noopener noreferrer"` before you show it, which [tells Google](https://developers.google.com/search/docs/crawling-indexing/qualify-outbound-links) that your users added the link.

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) may show the HTML.

## Available methods

A rich editor also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Editor | `RichEditor::new` | `NewRichEditor` | `RichEditor::make` | Edit formatted text. |
| Toolbar | `toolbar_buttons` | `ToolbarButtons`, `ToolbarItems`, `Tool` | `toolbarButtons` | Choose the buttons. |
| Fewer buttons | `without_toolbar_buttons` | `WithoutToolbarButtons` | `withoutToolbarButtons` | Remove buttons from the toolbar. |
| Menu | `ToolbarButtonGroup::new`, `icon`, `textual_buttons` | `NewToolbarButtonGroup`, `Icon`, `TextualButtons` | `ToolbarButtonGroup::make`, `icon`, `textualButtons` | Group buttons under one menu. |
| Floating toolbar | `floating_toolbars` | `FloatingToolbar` | `floatingToolbar` | Show buttons beside the cursor. |
| Scrolling toolbar | `without_sticky_toolbar` | `WithoutStickyToolbar` | `withoutStickyToolbar` | Let the toolbar scroll away. |
| Height | `min_height`, `max_height` | `MinHeight`, `MaxHeight` | `minHeight`, `maxHeight` | Set where the editor starts and stops growing. |
| Length | `max_length`, `min_length` | `MaxLength`, `MinLength` | `maxLength`, `minLength` | Limit the characters of the text. |
| Colors | `text_colors`, `TextColor::new`, `dark`, `TextColor::defaults` | `TextColors`, `NewTextColor`, `Dark`, `DefaultTextColors` | `textColors`, `TextColor::make`, `label`, `TextColor::defaults` | Choose the text colors. |
| Links | `link_protocols` | `LinkProtocols` | `linkProtocols` | Allow other kinds of link. |
| Image types | `file_attachments_accepted_file_types` | `FileAttachmentsAcceptedFileTypes` | `fileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `file_attachments_max_size` | `FileAttachmentsMaxSize` | `fileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Image storage | `file_attachments_disk`, `file_attachments_directory` | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | `fileAttachmentsDisk`, `fileAttachmentsDirectory` | Choose the disk and folder. |
| Image URLs | `file_attachments_visibility` | `FileAttachmentsVisibility` | `fileAttachmentsVisibility` | Use public or signed URLs. |
| Resizing | `resizable_images` | `ResizableImages` | `resizableImages` | Let the user resize images. |
| Deleted records | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | `withoutDeletingFilesWithRecord` | Keep images after their record. |
| Custom blocks | `custom_block`, `CustomBlock` | `CustomBlock`, `NewCustomBlock`, `Icon`, `RenderFunc`, `PreviewFunc` | `customBlocks`, `CustomBlock` | Insert blocks of your own. |
| Mentions | `mentions`, `Mentions::new`, `searchable_columns`, `scope`, `query_with` | `Mentions` | `mentions` | Mention records with `@`. |
| Merge tags | `merge_tags` | `MergeTags` | `mergeTags` | Insert values to fill in later. |
| Collaboration | `collaborative` | `Collaborative` | `collaborative` | Write together. |
| Extension | `extension`, `RichEditorExtension` | `Extension` | `extensions`, `RichContentExtension::make` | Add a TipTap extension. |
| Rendering | `rich_content::render`, `to_html`, `to_html_sync` | `NewRenderer`, `HTML`, `Document` | `RichContentRenderer::make`, `toHtml` | Turn stored text into HTML. |
| Tag values | `merge_tags_with`, `MergeTagValue` | `MergeTagsFunc`, `MergeTagsHTMLFunc` | `mergeTagsUsing` | Fill in the merge tags. |
