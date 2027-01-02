# Markdown Editor

Let your team write Markdown with a toolbar and a preview.

## Introduction

A Markdown editor lets your team write Markdown, with buttons for the common formatting. You may add it for a text column:

```php title="app/Admin/OrderResource.php" preview="A Notes editor holding Markdown with bold words and a list, with Write and Preview tabs above its toolbar."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\MarkdownEditor;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            MarkdownEditor::make($order->notes)->nullable(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

Your team writes in the **Write** tab and sees the result in the **Preview** tab. They may press Ctrl+B for bold, Ctrl+I for italic and Ctrl+K for a link, or use the Command key on a Mac. A shortcut only works if its button is in the toolbar.

If your team would rather see the formatting as they type, use a [rich editor](rich-editor.md). Like every field, a Markdown editor has methods for its [label, help and required mark](fields.md).

## Showing the Markdown

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) shows the formatted text when you call its `markdown` method. The column holds the text as your team wrote it, and Markdown may contain HTML. This method removes unsafe HTML before it shows the text.

:::warning
On your own site, remove unsafe HTML after you turn the Markdown into HTML.
:::

## Customizing the toolbar

You may choose the buttons using the `toolbarButtons` method. Each list is a group, and a line separates it from the next:

```php title="app/Admin/OrderResource.php" preview="An editor with five buttons, for bold, italic, links and two kinds of list."
use Halogen\Form\MarkdownEditor;
use Halogen\Schema\MarkdownEditorTool;

MarkdownEditor::make($order->notes)->nullable()->toolbarButtons([
    [MarkdownEditorTool::Bold, MarkdownEditorTool::Italic, MarkdownEditorTool::Link],
    [MarkdownEditorTool::BulletList, MarkdownEditorTool::OrderedList],
]),
```

The buttons are the cases of `MarkdownEditorTool`, such as `MarkdownEditorTool::Bold`. Their names are `Bold`, `Italic`, `Strike`, `Link`, `Heading`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Table`, `AttachFiles`, `Undo` and `Redo`. By default, the toolbar has all of them except `AttachFiles`.

To keep the default toolbar without a few buttons, use `withoutToolbarButtons`:

```php title="app/Admin/OrderResource.php" preview="The default toolbar without the table and code block buttons."
MarkdownEditor::make($order->notes)->nullable()->withoutToolbarButtons(
    MarkdownEditorTool::Table,
    MarkdownEditorTool::CodeBlock,
),
```

## Setting the height

By default, the editor starts 10rem tall. You may change this height using `minHeight`. To set the height where the text starts to scroll, use `maxHeight`:

```php title="app/Admin/OrderResource.php" preview="A shorter Notes editor."
use Halogen\Form\MarkdownEditor;

MarkdownEditor::make($order->notes)->nullable()
    ->minHeight('8rem')
    ->maxHeight('24rem'),
```

Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit how much your team writes using the `maxLength` method:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\MarkdownEditor;

MarkdownEditor::make($order->notes)->nullable()->maxLength(5_000),
```

The limit counts the characters of the Markdown, including its symbols. You may also use the other [validation rules](validation.md) for text.

## Setting a default value

You may start the create page with some text using the `default` method:

```php title="app/Admin/OrderResource.php" preview="A Notes editor on a Create form, starting with a line about gift wrap."
use Halogen\Form\MarkdownEditor;

MarkdownEditor::make($order->notes)->nullable()->default('**Gift wrap:** no'),
```

If the text depends on the user, return it from a function with `defaultUsing`:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

MarkdownEditor::make($order->notes)->nullable()
    ->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name.'.'),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Adding images

By default, your team can't upload images. You may allow it by adding the `AttachFiles` button to the toolbar:

```php title="app/Admin/OrderResource.php" preview="An editor with a button to attach images."
use Halogen\Form\MarkdownEditor;
use Halogen\Schema\MarkdownEditorTool;

MarkdownEditor::make($order->notes)->nullable()->toolbarButtons([
    [MarkdownEditorTool::Bold, MarkdownEditorTool::Link],
    [MarkdownEditorTool::AttachFiles],
]),
```

Your team may then press the button, paste an image into the text or drop it there. The editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. When someone saves the form, Halogen stores the images on the disk named `public` and writes their URLs into the Markdown.

Your team may also type the URL of an image on another site. The server refuses a URL on your own disk, unless the image already belongs to this text.

You may choose another disk using `fileAttachmentsDisk` and a folder using `fileAttachmentsDirectory`. To limit the images themselves, use `fileAttachmentsAcceptedFileTypes` for their types and `fileAttachmentsMaxSize` for their size:

```php title="app/Admin/OrderResource.php"
MarkdownEditor::make($order->notes)->nullable()
    ->toolbarButtons([[MarkdownEditorTool::Bold, MarkdownEditorTool::AttachFiles]])
    ->fileAttachmentsDisk('s3')
    ->fileAttachmentsDirectory('orders/notes')
    ->fileAttachmentsAcceptedFileTypes('image/jpeg', 'image/png')
    ->fileAttachmentsMaxSize(8_192)
    ->withoutDeletingFilesWithRecord(),
```

The size is a number of kilobytes, each of 1,024 bytes. The image also has to fit your server's own limit on uploads.

:::note
Markdown holds the image's URL, so the disk must serve public URLs. The panel doesn't start unless `config/filesystems.php` sets the disk's `visibility` to `public`. If your images are private, use a [rich editor](rich-editor.md#choosing-where-images-go).
:::

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. To keep them, call `withoutDeletingFilesWithRecord`, as this example does.

## Available methods

A Markdown editor also has the [methods fields share](fields.md) and the [validation rules](validation.md) for text.

| Option | Method | Does |
|---|---|---|
| Editor | `MarkdownEditor::make` | Edit Markdown with a preview. |
| Toolbar | `toolbarButtons` | Choose the buttons. |
| Fewer buttons | `withoutToolbarButtons` | Remove buttons from the toolbar. |
| Height | `minHeight`, `maxHeight` | Set the height and where the text scrolls. |
| Length | `maxLength` | Limit the number of characters. |
| Default | `default`, `defaultUsing` | Start a new record with some text. |
| Image storage | `fileAttachmentsDisk`, `fileAttachmentsDirectory` | Choose the disk and folder. |
| Image types | `fileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `fileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Deleted records | `withoutDeletingFilesWithRecord` | Keep images after their record. |
