# Markdown Editor

Let your team write Markdown with a toolbar and a preview.

## Introduction

A Markdown editor lets your team write Markdown, with buttons for the common formatting. You may add it for a string field:

```go title="admin/orders.go" preview="A Notes editor holding Markdown with bold words and a list, with Write and Preview tabs above its toolbar."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders takes the notes on an order in Markdown.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewMarkdownEditor(&o.Notes),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

```

Your team writes in the **Write** tab and sees the result in the **Preview** tab. They may press Ctrl+B for bold, Ctrl+I for italic and Ctrl+K for a link, or use the Command key on a Mac. A shortcut only works if its button is in the toolbar.

If your team would rather see the formatting as they type, use a [rich editor](rich-editor.md). Like every field, a Markdown editor has methods for its [label, help and required mark](fields.md).

## Showing the Markdown

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) shows the formatted text when you call its `Markdown` method. The column holds the text as your team wrote it, and Markdown may contain HTML. This method removes unsafe HTML before it shows the text.

:::warning
On your own site, remove unsafe HTML after you turn the Markdown into HTML.
:::

## Customizing the toolbar

You may choose the buttons using the `ToolbarButtons` method. Each list is a group, and a line separates it from the next:

```go title="admin/orders.go" preview="An editor with five buttons, for bold, italic, links and two kinds of list."
form.NewMarkdownEditor(&o.Notes).ToolbarButtons(
	[]schema.MarkdownEditorTool{
		schema.MarkdownEditorToolBold,
		schema.MarkdownEditorToolItalic,
		schema.MarkdownEditorToolLink,
	},
	[]schema.MarkdownEditorTool{
		schema.MarkdownEditorToolBulletList,
		schema.MarkdownEditorToolOrderedList,
	},
),
```

The buttons are the `schema.MarkdownEditorTool` constants, such as `schema.MarkdownEditorToolBold`. Their names are `Bold`, `Italic`, `Strike`, `Link`, `Heading`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Table`, `AttachFiles`, `Undo` and `Redo`. By default, the toolbar has all of them except `AttachFiles`.

To keep the default toolbar without a few buttons, use `WithoutToolbarButtons`:

```go title="admin/orders.go" preview="The default toolbar without the table and code block buttons."
form.NewMarkdownEditor(&o.Notes).
	WithoutToolbarButtons(schema.MarkdownEditorToolTable, schema.MarkdownEditorToolCodeBlock),
```

## Setting the height

By default, the editor starts 10rem tall. You may change this height using `MinHeight`. To set the height where the text starts to scroll, use `MaxHeight`:

```go title="admin/orders.go" preview="A shorter Notes editor."
form.NewMarkdownEditor(&o.Notes).MinHeight("8rem").MaxHeight("24rem"),
```

Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit how much your team writes using the `MaxLength` method:

```go title="admin/orders.go"
form.NewMarkdownEditor(&o.Notes).MaxLength(5_000),
```

The limit counts the characters of the Markdown, including its symbols. You may also use the other [validation rules](validation.md) for text.

## Setting a default value

You may start the create page with some text using the `Default` method:

```go title="admin/orders.go" preview="A Notes editor on a Create form, starting with a line about gift wrap."
form.NewMarkdownEditor(&o.Notes).Default("**Gift wrap:** no"),
```

If the text depends on the user, return it from a function with `DefaultFunc`:

```go title="admin/orders.go"
form.NewMarkdownEditor(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
	return "Taken by " + auth.User[models.User](ctx).Name + ".", nil
}),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Adding images

By default, your team can't upload images. You may allow it by adding the `AttachFiles` button to the toolbar:

```go title="admin/orders.go" preview="An editor with a button to attach images."
form.NewMarkdownEditor(&o.Notes).ToolbarButtons(
	[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolLink},
	[]schema.MarkdownEditorTool{schema.MarkdownEditorToolAttachFiles},
),
```

Your team may then press the button, paste an image into the text or drop it there. The editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. When someone saves the form, Halogen stores the images on the disk named `public` and writes their URLs into the Markdown.

Your team may also type the URL of an image on another site. The server refuses a URL on your own disk, unless the image already belongs to this text.

You may choose another disk using `FileAttachmentsDisk` and a folder using `FileAttachmentsDirectory`. To limit the images themselves, use `FileAttachmentsAcceptedFileTypes` for their types and `FileAttachmentsMaxSize` for their size:

```go title="admin/orders.go"
form.NewMarkdownEditor(&o.Notes).
	ToolbarButtons([]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolAttachFiles}).
	FileAttachmentsDisk("s3").
	FileAttachmentsDirectory("orders/notes").
	FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png").
	FileAttachmentsMaxSize(8_192).
	WithoutDeletingFilesWithRecord(),
```

The size is a number of kilobytes, each of 1,024 bytes. The image also has to fit your server's own limit on uploads.

:::note
Markdown holds the image's URL, so the disk must serve public URLs. If your images are private, use a [rich editor](rich-editor.md#choosing-where-images-go).
:::

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. To keep them, call `WithoutDeletingFilesWithRecord`, as this example does.

## Available methods

A Markdown editor also has the [methods fields share](fields.md) and the [validation rules](validation.md) for text.

| Option | Method | Does |
|---|---|---|
| Editor | `NewMarkdownEditor` | Edit Markdown with a preview. |
| Toolbar | `ToolbarButtons` | Choose the buttons. |
| Fewer buttons | `WithoutToolbarButtons` | Remove buttons from the toolbar. |
| Height | `MinHeight`, `MaxHeight` | Set the height and where the text scrolls. |
| Length | `MaxLength` | Limit the number of characters. |
| Default | `Default`, `DefaultFunc` | Start a new record with some text. |
| Image storage | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | Choose the disk and folder. |
| Image types | `FileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `FileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Deleted records | `WithoutDeletingFilesWithRecord` | Keep images after their record. |
