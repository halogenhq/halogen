---
title: Rich Editor
description: Let your team format text with headings, lists, links and images, and render it on your site.
type: reference
related:
  - forms/markdown-editor
  - forms/textarea
  - panels/collaboration
  - infolists/text-entry
filament: RichEditor
api:
  rust: halogen::form::RichEditor
  go: halogenhq.dev/halogen/form.RichEditor
---

## Introduction

A rich editor lets your team format text as they would in a word processor. :rust[Bind it to a text column:]:go[Bind it to a string field:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/1]{meta='title="src/admin/resources/products.rs" preview="A Description editor holding a sentence with bold words and a list, under a toolbar of formatting buttons."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/1]{meta='title="admin/products.go"'}

The column holds HTML. When the form is saved, the server keeps only the formatting that the editor can write and removes the rest. An empty editor saves null, or an empty string if the column can't be null.

You may store a JSON document instead of HTML. :rust[Give the column the type `serde_json::Value`, or an `Option` of one, and Halogen saves the document that TipTap, the editor's library, uses.]:go[Give the field the type `db.JSON[map[string]any]`, or a pointer to one, and Halogen saves the document that TipTap, the editor's library, uses.]

If your team prefers to write Markdown, use a [Markdown editor](markdown-editor.md). For text without formatting, use a [textarea](textarea.md). Like every field, a rich editor has methods for its [label, help and required mark](fields.md).

## Customizing the toolbar

You may choose the buttons using the :rust[`toolbar_buttons`]:go[`ToolbarButtons`] method. Each list is a group, and a line separates it from the next:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/3]{meta='title="src/admin/resources/products.rs" preview="An editor with five buttons, for bold, italic, links and two kinds of list."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/3]{meta='title="admin/products.go"'}

Buttons that don't fit on a narrow screen move into a menu at the end of the toolbar. Point at a button to see its name and its keyboard shortcut.

### Available buttons

The default toolbar has the buttons marked below. The names are those of :rust[`RichEditorTool`, such as `RichEditorTool::Bold`]:go[the `schema.RichEditorTool` constants, such as `schema.RichEditorToolBold`]:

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

`Lead` marks an opening paragraph, and `Details` adds a section that the reader can fold. `Table` inserts three columns and two rows, and `Grid` puts text in two columns.

More buttons change a table or a grid that is already there. Their names start with `Table` and `Grid`, such as `TableAddRowAfter` and `GridDeleteColumn`. They fit best in a [floating toolbar](#showing-tools-beside-the-text).

### Removing buttons

To keep the default toolbar without a few buttons, use :rust[`without_toolbar_buttons`]:go[`WithoutToolbarButtons`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/5]{meta='title="src/admin/resources/products.rs" preview="The default toolbar without the subscript and superscript buttons."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/5]{meta='title="admin/products.go"'}

This also removes the buttons from any menu that holds them.

### Grouping buttons in a menu

You may put several buttons under one menu using :rust[`ToolbarButtonGroup::new`. Convert each item with `into`, so buttons and menus can share a list:]:go[`form.NewToolbarButtonGroup`. Pass the groups to `ToolbarItems`, and wrap each plain button in `form.Tool`:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/4]{meta='title="src/admin/resources/products.rs" preview="An editor with an open Heading menu that lists Heading 2 and Heading 3, beside an alignment menu."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/4]{meta='title="admin/products.go"'}

By default, a menu shows its buttons as icons. The :rust[`textual_buttons`]:go[`TextualButtons`] method adds their names, as in the heading menu above.

The menu's own icon follows the button that is active in the text. You may choose an icon that stays the same using the :rust[`icon`]:go[`Icon`] method.

### Showing tools beside the text

A floating toolbar appears next to the text when the cursor is in a certain place, such as a table. Add one using :rust[`floating_toolbars`]:go[`FloatingToolbar`]. In this example, your team inserts a table from the main toolbar, then changes its rows from the floating one:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/6]{meta='title="src/admin/resources/products.rs" preview="A table of product features, with a floating toolbar of three buttons above the cell that holds the cursor."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/6]{meta='title="admin/products.go"'}

:rust[List every floating toolbar in one call, since a second call replaces the first.]:go[Call the method again for each place.] You may choose :rust[`RichEditorNode::Paragraph`]:go[`form.RichEditorNodeParagraph`] and the same names for `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` and `Grid`. If the cursor is in two of them, the innermost one shows its toolbar.

### Letting the toolbar scroll away

By default, the toolbar stays in view while your team scrolls through a long text. You may turn this off using :rust[`without_sticky_toolbar`]:go[`WithoutStickyToolbar`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/without-sticky-toolbar]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/without-sticky-toolbar]{meta='title="admin/products.go"'}

## Setting the height

The editor starts 10rem tall and grows with its text. You may change where it starts and where it stops using :rust[`min_height` and `max_height`]:go[`MinHeight` and `MaxHeight`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/8]{meta='title="src/admin/resources/products.rs" preview="An editor with room for more text under a short description."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/8]{meta='title="admin/products.go"'}

Text beyond the maximum scrolls inside the editor. Both methods take a CSS length, such as `16rem` or `400px`.

## Choosing the text colors

The `TextColor` button offers eight colors by default. You may offer your own using the :rust[`text_colors`]:go[`TextColors`] method. Add the button to the toolbar too:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/7]{meta='title="src/admin/resources/products.rs" preview="An open color menu offering the default color, Brand and Sale, over a description with colored words."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/7]{meta='title="admin/products.go"'}

Each color has a name, a label and a CSS color. The :rust[`dark`]:go[`Dark`] method sets the color for dark mode. Without it, both modes use the same one.

The text stores the name, so you may change the color later. If you remove a color from the list, the text loses it at the next save. A name may hold letters, digits, hyphens and underscores.

To add to the default colors rather than replace them, start from :rust[`TextColor::defaults()`]:go[`richcontent.DefaultTextColors()`].

## Allowing other links

A link may start with `http`, `https`, `mailto` or `tel`. You may allow others using the :rust[`link_protocols`]:go[`LinkProtocols`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/link-protocols]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/link-protocols]{meta='title="admin/products.go"'}

Protocols that can run code or hold a file, such as `javascript` and `data`, are refused. The panel doesn't start if you list one.

## Adding images

Your team may add images with the `AttachFiles` button. By default, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB.

You may choose the types using :rust[`file_attachments_accepted_file_types`]:go[`FileAttachmentsAcceptedFileTypes`] and the largest size using :rust[`file_attachments_max_size`]:go[`FileAttachmentsMaxSize`]. The size is a number of kilobytes, each of 1,024 bytes:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/attachment-limits]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/attachment-limits]{meta='title="admin/products.go"'}

:::rust
The upload also has to fit your server's own limit. In Laravel, this is 16 MB unless you raise it with `LimitUploads`.
:::

:::go
The upload also has to fit your server's own limit on the size of a request.
:::

### Choosing where images go

By default, images go to the root of your application's default disk. You may choose another disk using :rust[`file_attachments_disk`]:go[`FileAttachmentsDisk`] and a folder using :rust[`file_attachments_directory`]:go[`FileAttachmentsDirectory`]. The :rust[`file_attachments_visibility`]:go[`FileAttachmentsVisibility`] method chooses between public and signed URLs:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/9]{meta='title="admin/products.go"'}

By default, images are private, and the editor shows them with signed URLs that expire after 30 minutes. If you choose the disk named `public`, they have public URLs. For any other public disk, such as the bucket above, set the visibility yourself.

The text keeps the path of a private image, not its URL. Use Halogen to [render the text](#rendering-the-text), so each image gets a URL that works.

### Resizing images

You may let your team drag an image to another size using the :rust[`resizable_images`]:go[`ResizableImages`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/resizable-images]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/resizable-images]{meta='title="admin/products.go"'}

The image keeps its proportions, and the text stores its width and height.

### Removing images

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. If your site still needs them then, use :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/without-deleting-files]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/without-deleting-files]{meta='title="admin/products.go"'}

## Inserting custom blocks

You may let your team insert blocks of your own, such as a card that suggests another product. A block has a form for its values and a function that returns its HTML.

:::rust
Implement `CustomBlock` on a struct that holds the values. Derive `halogen::Input` so you can bind the select to `ProductCard::product_id`. The `label` method names the block in the menu, `form` returns its fields and `render` returns its HTML:
:::

:::go
Pass an ID, a label and the form to `form.NewCustomBlock`, then pass the function that returns the HTML to `RenderFunc`:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/10]{meta='title="src/admin/blocks/product_card.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/product_card.go#forms/rich-editor/10]{meta='title="admin/product_card.go"'}

The :rust[`icon`]:go[`Icon`] is optional. The form is built each time the window opens, so its options may come from the database.

The form can't upload files or choose records through a relationship. Its fields can't use :rust[`unique`]:go[`Unique`] or a [policy](../users/authorization.md). :go[They can't take their options from another field either.]

:::warning
Halogen shows the block's HTML as you return it. Render it with a view, which escapes the values.
:::

Then add the block to the editor using :rust[`custom_block`]:go[`CustomBlock`], and add the `CustomBlocks` button to the toolbar:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/11]{meta='title="src/admin/resources/products.rs" preview="An open Insert a block menu that offers Product card."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/cards.go#forms/rich-editor/11]{meta='title="admin/products.go"'}

The text stores the block's ID and its values. If you remove a block from the editor, the text loses it at the next save.

### Changing the preview

In the editor, a block looks as it does on your site. You may show something shorter using :rust[`preview`]:go[`PreviewFunc`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/block-preview]{meta='title="src/admin/blocks/product_card.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/blocks/description.go#forms/rich-editor/block-preview]{meta='title="admin/product_card.go"'}

### Showing blocks on the View page

If the resource has an [infolist](../infolists/index.md), name the block on the [text entry](../infolists/text-entry.md) that shows the HTML using :rust[`custom_block`]:go[`CustomBlock`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/block-entry]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/cards.go#forms/rich-editor/block-entry]{meta='title="admin/products.go"'}

The page shows the HTML that the block returns, as your site does. It leaves out a block that the entry doesn't name. Without an infolist, the View page shows the editor's own blocks as the editor previews them.

## Mentioning records

You may let your team mention a record by typing `@` and a few letters of its name. :rust[Pass the column to show to `Mentions::new`. The editor searches that column, unless you list the columns to search with `searchable_columns`:]:go[Pass the column to show to the `Mentions` method. The editor searches that column, unless you list the columns to search after it:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/12]{meta='title="admin/orders.go"'}

The model needs a [resource](../resources/index.md) in the same panel. The editor offers up to 50 matches, and only the records that this resource lets the user list.

The text stores the record's key and the name it had at that moment. If the record is renamed later, the mention keeps the old name.

:::rust
You may offer only some of the records using `query_with`. Your function receives the query and the user:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/mentions-query]{meta='title="src/admin/resources/orders.rs"'}

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in an email. Pass the names and labels to :rust[`merge_tags`]:go[`MergeTags`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/13]{meta='title="src/admin/actions/email_customer.rs" preview="An open Insert a merge tag menu that offers First name and Order number."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/order_email.go#forms/rich-editor/13]{meta='title="admin/email_customer.go"'}

Your team inserts a tag by typing `{{`, or with the `MergeTags` button if you add it to the toolbar. The text keeps only the tags that you list. You choose the values when you [render the text](#rendering-the-text).

## Writing together

Several people may write in the same editor at once using the :rust[`collaborative`]:go[`Collaborative`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/15]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/15]{meta='title="admin/products.go"'}

What they type is a shared draft. The record only changes when someone saves the form.

The panel keeps the drafts in a table that you add using :rust[`collaboration_drafts`]:go[`CollaborationDrafts`], and it needs a connection between the browsers. See [collaboration](../panels/collaboration.md#collaborative-editing) to set them up. It works on the Edit page, and not inside a repeater.

## Adding TipTap extensions

You may add features to the editor with a [TipTap](https://tiptap.dev) extension. Declare the HTML and the nodes that it writes, so the server keeps them when the form is saved:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/callouts.go#forms/rich-editor/14]{meta='title="admin/products.go"'}

:rust[`ELEMENTS` lists each HTML element with its attributes. `NODES` lists the JSON nodes, and `MARKS` lists the marks.]:go[`Elements` lists each HTML element with its attributes. `Nodes` lists the JSON nodes, and `Marks` lists the marks.]

Then register the extension under the same name in your panel's [asset module](../customization/custom-components.md). The file you load exports a list of TipTap extensions as its default:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenEditorExtensions } from '@halogenhq/core/registry';

registerHalogenEditorExtensions('callouts', () => import('./halogen/callouts'));
```

If the name isn't registered, the editor works without the extension and logs an error in the browser's console.

## Rendering the text

To show the text on your site or in an email, :rust[pass it to `rich_content::render` and call `to_html`]:go[create a renderer with `richcontent.NewRenderer` and pass the text to its `HTML` method].

If the text has merge tags, fill them in using :rust[`merge_tags_with`]:go[`MergeTagsFunc`]. Your function receives :rust[each tag as a variant of your enum and returns its text]:go[the name of each tag and returns its text, or `false` if it has none]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/16]{meta='title="src/mail/order_email.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/emails/order_email.go#forms/rich-editor/16]{meta='title="emails/order_email.go"'}

Halogen checks the HTML again before it returns it, and escapes the values. A tag without a value shows its name in braces. :go[For a JSON document, call `Document` instead of `HTML`.]

Repeat the options of the editor that wrote the text, such as its blocks, colors and disk. Anything that the renderer doesn't know is left out:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/mod.rs#forms/rich-editor/render-options]{meta='title="src/storefront/description.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/storefront/description.go#forms/rich-editor/render-options]{meta='title="storefront/description.go"'}

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) can show the HTML.

## Available methods

A rich editor also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Editor | `RichEditor::new` | `NewRichEditor` | Edit formatted text. |
| Toolbar | `toolbar_buttons` | `ToolbarButtons`, `ToolbarItems`, `Tool` | Choose the buttons. |
| Fewer buttons | `without_toolbar_buttons` | `WithoutToolbarButtons` | Remove buttons from the toolbar. |
| Menu | `ToolbarButtonGroup::new`, `icon`, `textual_buttons` | `NewToolbarButtonGroup`, `Icon`, `TextualButtons` | Group buttons under one menu. |
| Floating toolbar | `floating_toolbars` | `FloatingToolbar` | Show buttons beside the cursor. |
| Scrolling toolbar | `without_sticky_toolbar` | `WithoutStickyToolbar` | Let the toolbar scroll away. |
| Height | `min_height`, `max_height` | `MinHeight`, `MaxHeight` | Set where the editor starts and stops growing. |
| Colors | `text_colors`, `TextColor::new`, `dark`, `TextColor::defaults` | `TextColors`, `NewTextColor`, `Dark`, `DefaultTextColors` | Choose the text colors. |
| Links | `link_protocols` | `LinkProtocols` | Allow other kinds of link. |
| Image types | `file_attachments_accepted_file_types` | `FileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `file_attachments_max_size` | `FileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Image storage | `file_attachments_disk`, `file_attachments_directory` | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | Choose the disk and folder. |
| Image URLs | `file_attachments_visibility` | `FileAttachmentsVisibility` | Use public or signed URLs. |
| Resizing | `resizable_images` | `ResizableImages` | Let the user resize images. |
| Deleted records | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Keep images after their record. |
| Custom blocks | `custom_block`, `CustomBlock` | `CustomBlock`, `NewCustomBlock`, `Icon`, `RenderFunc`, `PreviewFunc` | Insert blocks of your own. |
| Mentions | `mentions`, `Mentions::new`, `searchable_columns`, `query_with` | `Mentions` | Mention records with `@`. |
| Merge tags | `merge_tags` | `MergeTags` | Insert values to fill in later. |
| Collaboration | `collaborative` | `Collaborative` | Write together. |
| Extension | `extension`, `RichEditorExtension` | `Extension` | Add a TipTap extension. |
| Rendering | `rich_content::render`, `to_html` | `NewRenderer`, `HTML`, `Document` | Turn stored text into HTML. |
| Tag values | `merge_tags_with` | `MergeTagsFunc` | Fill in the merge tags. |
