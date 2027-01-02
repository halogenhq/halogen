# Rich Editor

Let your team format text with headings, lists, links and images, and render it on your site.

## Introduction

A rich editor lets your team format text as they would in a word processor. You may add it for a text column:

```php title="app/Admin/ProductResource.php" preview="A Description editor holding a sentence with bold words and a list, under a toolbar of formatting buttons."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            RichEditor::make($product->description)->nullable(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

The column holds HTML. When someone saves the form, the server keeps only the formatting that the editor can write, and removes the rest. Content that nobody changed stays as it is stored. An empty editor saves an empty string, or null if you call `nullable` on the field.

You may store a JSON document instead of HTML. Cast the column to `array` in your model. The document has the format of TipTap, the library that the editor is built on.

If your team prefers to write Markdown, use a [Markdown editor](markdown-editor.md). For text without formatting, use a [textarea](textarea.md).

Like every field, a rich editor has methods for its [label, help and required mark](fields.md).

## Customizing the toolbar

You may choose the buttons using the `toolbarButtons` method. Each list is a group, and a line separates it from the next:

```php title="app/Admin/ProductResource.php" preview="An editor with five buttons, for bold, italic, links and two kinds of list."
use Halogen\Form\RichEditor;
use Halogen\Schema\RichEditorTool;

RichEditor::make($product->description)->nullable()->toolbarButtons([
    [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
    [RichEditorTool::BulletList, RichEditorTool::OrderedList],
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

To keep the default toolbar without a few buttons, use `withoutToolbarButtons`:

```php title="app/Admin/ProductResource.php" preview="The default toolbar without the subscript and superscript buttons."
RichEditor::make($product->description)->nullable()->withoutToolbarButtons(
    RichEditorTool::Subscript,
    RichEditorTool::Superscript,
),
```

This also removes the buttons from any menu that holds them.

### Grouping buttons in a menu

You may put several buttons under one menu using `ToolbarButtonGroup::make`. Buttons and menus may share a list:

```php title="app/Admin/ProductResource.php" preview="An editor with an open Heading menu that lists Heading 2 and Heading 3, beside an alignment menu."
use Halogen\Form\ToolbarButtonGroup;
use Halogen\Schema\Icon;

RichEditor::make($product->description)->nullable()->toolbarButtons([
    [RichEditorTool::Bold, RichEditorTool::Italic],
    [
        ToolbarButtonGroup::make('Heading', [RichEditorTool::H2, RichEditorTool::H3])
            ->icon(Icon::Type)
            ->textualButtons(),
        ToolbarButtonGroup::make('Alignment', [
            RichEditorTool::AlignStart,
            RichEditorTool::AlignCenter,
            RichEditorTool::AlignEnd,
        ]),
    ],
]),
```

By default, a menu shows its buttons as icons. The `textualButtons` method adds their names, as in the heading menu above.

The menu itself shows the icon of the button that is active in the text. You may choose an icon that stays the same using the `icon` method.

### Showing tools beside the text

A floating toolbar appears next to the text while the cursor is in a certain place, such as a table. You may add one using `floatingToolbar`. In this example, your team inserts a table from the main toolbar, then changes its rows from the floating one:

```php title="app/Admin/ProductResource.php" preview="A table of product features, with a floating toolbar of three buttons above the cell that holds the cursor."
use Halogen\Form\RichEditorNode;

RichEditor::make($product->description)->nullable()
    ->toolbarButtons([
        [RichEditorTool::Bold, RichEditorTool::Italic],
        [RichEditorTool::Table],
    ])
    ->floatingToolbar(
        RichEditorNode::Table,
        RichEditorTool::TableAddRowAfter,
        RichEditorTool::TableDeleteRow,
        RichEditorTool::TableToggleHeaderRow,
    ),
```

Call the method once for each place, with all of its buttons.

A place is a value such as `RichEditorNode::Paragraph`. You may also choose `Heading`, `Lead`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Image`, `Details`, `Table` or `Grid`. If the cursor is in two of them, the innermost one shows its toolbar.

### Letting the toolbar scroll away

By default, the toolbar stays in view while your team scrolls through a long text. You may turn this off using `withoutStickyToolbar`:

```php title="app/Admin/ProductResource.php"
RichEditor::make($product->description)->nullable()->withoutStickyToolbar(),
```

## Setting the height

By default, the editor is 10rem tall and grows with its text. You may choose the height it starts at and the height it stops at using `minHeight` and `maxHeight`:

```php title="app/Admin/ProductResource.php" preview="An editor with room for more text under a short description."
use Halogen\Form\RichEditor;

RichEditor::make($product->description)->nullable()
    ->minHeight('16rem')
    ->maxHeight('40rem'),
```

Longer text scrolls inside the editor. Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit the characters of the text using `maxLength`, and ask for a few of them using `minLength`. Show [the count](fields.md#counting-characters) below the editor, so that your team sees what's left:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RichEditor;
use Halogen\Form\Slot;

RichEditor::make($product->description)->nullable()
    ->maxLength(300)
    ->belowContent(Slot::characterCount()),
```

Only the text counts, the captions of images included. Formatting, links, images and line ends don't, and a mention counts as the name it shows. The editor lets someone write past the limit, where the count turns red, and the save asks for a shorter text.

## Choosing the text colors

By default, the `TextColor` button offers eight colors. You may offer your own using the `textColors` method. The button isn't in the default toolbar, so add it too:

```php title="app/Admin/ProductResource.php" preview="An open color menu offering the default color, Brand and Sale, over a description with colored words."
use Halogen\Form\RichEditor;
use Halogen\RichContent\TextColor;
use Halogen\Schema\RichEditorTool;

RichEditor::make($product->description)->nullable()
    ->toolbarButtons([[RichEditorTool::Bold, RichEditorTool::TextColor]])
    ->textColors(
        TextColor::make('brand', '#3654d5', '#9aaef5')->label('Brand'),
        TextColor::make('sale', '#dc2626', '#f87171')->label('Sale'),
    ),
```

Each color has a name, a label and a CSS color. The third argument is the color for dark mode, and the `label` method sets the label.

The text stores the name, so you may change the color later. If you remove a color from the list, the text loses it the next time someone saves. A name may hold letters, digits, hyphens and underscores.

To keep the default colors and add your own, start from `TextColor::defaults()`.

## Allowing other links

By default, a link may start with `http`, `https`, `mailto` or `tel`. You may allow others using the `linkProtocols` method:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RichEditor;

RichEditor::make($product->description)->nullable()->linkProtocols('sms'),
```

You can't allow a protocol that may run code or hold a file, such as `javascript` or `data`. If you list one, the panel doesn't start.

## Adding images

Your team may add an image with the `AttachFiles` button, paste it into the text or drop it where it goes. By default, the editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. If you leave the button out of the toolbar, the editor takes no images.

You may choose the types using `fileAttachmentsAcceptedFileTypes` and the largest size using `fileAttachmentsMaxSize`. The size is a number of kilobytes, each of 1,024 bytes:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RichEditor;

RichEditor::make($product->description)->nullable()
    ->fileAttachmentsAcceptedFileTypes('image/jpeg', 'image/png')
    ->fileAttachmentsMaxSize(4_096),
```

The upload also has to fit PHP's own limits, `upload_max_filesize` and `post_max_size`.

### Choosing where images go

By default, images go to the root of your application's default disk. You may choose another disk using `fileAttachmentsDisk` and a folder using `fileAttachmentsDirectory`. The `fileAttachmentsVisibility` method chooses between public and signed URLs:

```php title="app/Admin/ProductResource.php"
use Halogen\Files\FileVisibility;

RichEditor::make($product->description)->nullable()
    ->fileAttachmentsDisk('s3')
    ->fileAttachmentsDirectory('products/descriptions')
    ->fileAttachmentsVisibility(FileVisibility::Public),
```

By default, images are private, and the editor shows them with signed URLs that work for at least 30 minutes. If `config/filesystems.php` sets the disk's `visibility` to `public`, they have public URLs. For any other public disk, set the visibility yourself, as above.

The text keeps the path of a private image, not its URL. Use Halogen to [render the text](#rendering-the-text), so each image gets a URL that works.

### Describing an image

When someone selects an image, a button lets them write its alternative text. A screen reader reads this text aloud, and a browser shows it if the image doesn't load.

An image that someone adds has an empty text, which tells a screen reader to skip it. That suits an image that is only a decoration. Your site receives the text in the `alt` attribute of the image.

### Captioning an image

When someone selects an image, the **Caption** button opens a line below it for words that every reader sees, such as who took the photo. They may format these words and link them. The down arrow moves from a selected image into its caption, Enter goes on below the image, and Backspace in an empty caption removes the caption alone.

A caption doesn't replace the alternative text, so write both for an image that says something. Your site receives the image and its caption in a `<figure>`, with the words in its `<figcaption>`. An image without a caption stays a plain `<img>`.

### Resizing images

You may let your team drag an image to another size using the `resizableImages` method:

```php title="app/Admin/ProductResource.php"
RichEditor::make($product->description)->nullable()->resizableImages(),
```

The image keeps its proportions, and the text stores its width and height.

### Removing images

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. If your site still needs them then, use `withoutDeletingFilesWithRecord`:

```php title="app/Admin/ProductResource.php"
RichEditor::make($product->description)->nullable()->withoutDeletingFilesWithRecord(),
```

## Inserting custom blocks

You may let your team insert blocks of your own, such as a card that suggests another product. A block has a form for its values and a function that returns its HTML.

Extend `CustomBlock` with a class that holds the values. The `id` and `label` methods name the block, `form` returns its fields and `render` returns its HTML:

```php title="app/Admin/Blocks/ProductCard.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

/** A card that suggests another product of the catalog. */
final readonly class ProductCard extends CustomBlock
{
    public function __construct(public int $product_id) {}

    public static function id(): string
    {
        return 'product-card';
    }

    public static function label(): string
    {
        return 'Product card';
    }

    public static function icon(): Icon
    {
        return Icon::Package;
    }

    public static function form(Columns $block): Form
    {
        $active = Product::query()->where('status', ProductStatus::Active)->orderBy('name')->get();

        return Form::make([
            Select::make($block->product_id)
                ->label('Product')
                ->options($active->mapWithKeys(fn (Product $product): array => [$product->id => $product->name])->all())
                ->searchable()
                ->required(),
        ]);
    }

    /** Nothing once the product is deleted. */
    public function render(): Htmlable
    {
        $product = Product::query()->find($this->product_id);

        return new HtmlString($product === null ? '' : view('blocks.product-card', ['product' => $product])->render());
    }
}
```

The `icon` is optional. The form is built each time the window opens, so its options may come from the database.

The form can't upload files or choose records through a relationship. Its fields can't use `unique` or a [policy](../users/authorization.md). They can't take their options from another field or run `afterStateUpdated` either.

:::warning
Halogen shows the block's HTML as you return it. Render it with a view, which escapes the values.
:::

Then add the block to the editor using `customBlocks`, and add the `CustomBlocks` button to the toolbar:

```php title="app/Admin/ProductResource.php" preview="An open Insert a block menu that offers Product card."
use App\Admin\Blocks\ProductCard;
use Halogen\Form\RichEditor;
use Halogen\Schema\RichEditorTool;

RichEditor::make($product->description)->nullable()
    ->toolbarButtons([
        [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
        [RichEditorTool::CustomBlocks],
    ])
    ->customBlocks(ProductCard::class),
```

The text stores the block's ID and its values. If you remove a block from the editor, the text loses it the next time someone saves.

### Changing the preview

By default, a block looks the same in the editor as on your site. You may show something shorter in the editor using `preview`:

```php title="app/Admin/Blocks/ProductCard.php"
public function preview(): Htmlable
{
    $name = Product::query()->find($this->product_id)?->name;

    return new HtmlString(view('blocks.product-card-preview', ['name' => $name])->render());
}
```

### Showing blocks on the View page

If the resource has an [infolist](../infolists/index.md), name the block on the [text entry](../infolists/text-entry.md) that shows the HTML using `customBlocks`:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\TextEntry;

TextEntry::make($product->description)
    ->html()
    ->customBlocks(ProductCard::class),
```

The page shows the HTML that the block returns, as your site does. It leaves out a block that the entry doesn't name. Without an infolist, the View page shows the blocks of the editor as the editor previews them.

## Mentioning records

You may let your team mention a record by typing `@` and a few letters of its name. Pass the model and the column to show to the `mentions` method. The editor searches that column, unless you list the columns to search after it:

```php title="app/Admin/OrderResource.php"
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\RichEditor;

RichEditor::make($order->notes)->nullable()->mentions(
    Product::class,
    fn (Columns $product) => $product->name,
    fn (Columns $product): array => [$product->name, $product->sku],
),
```

The model needs a [resource](../resources/index.md) in the same panel. The editor only offers the records that this resource lets the user list, up to 50 at a time.

The text stores the record's key and the name it had at that moment. If the record is renamed later, the mention keeps the old name.

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in an email. Pass the names and labels to `mergeTags`:

```php title="app/Admin/Actions/OrderEmail.php"
use Halogen\Action\Input;

final readonly class OrderEmail implements Input
{
    public function __construct(public string $message) {}
}
```

```php title="app/Admin/Actions/EmailCustomer.php" preview="An open Insert a merge tag menu that offers First name and Order number."
use App\Mail\OrderMessage;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\RichEditor;
use Halogen\Schema\RichEditorTool;
use Illuminate\Support\Facades\Mail;

/** @extends Action<Order, OrderEmail> */
final class EmailCustomer extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(OrderEmail::class, fn (Columns $email): array => [
            RichEditor::make($email->message)
                ->toolbarButtons([
                    [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                    [RichEditorTool::MergeTags],
                ])
                ->mergeTags(['first_name' => 'First name', 'order_number' => 'Order number']),
        ]);
    }

    public function handle(Order $order, OrderEmail $input): null
    {
        Mail::to($order->customer)->send(new OrderMessage($order, $input->message));

        return null;
    }
}
```

Your team types `{{` to insert a tag. They may also use the `MergeTags` button if you add it to the toolbar. The text only keeps the tags that you list. You choose the values when you [render the text](#rendering-the-text).

## Writing together

You may let several people write in the same editor at once using the `collaborative` method:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RichEditor;

RichEditor::make($product->description)->nullable()->collaborative(),
```

What they type is a shared draft. The record only changes when someone saves the form.

You need two things first: a table for the drafts, which you add using `collaborationDrafts`, and a live connection between the browsers. The [collaboration page](../panels/collaboration.md#collaborative-editing) shows how to set up both. Writing together works on the edit page, and not inside a repeater.

## Adding TipTap extensions

You may add features to the editor with a [TipTap](https://tiptap.dev) extension. List the HTML and the nodes that it writes, or the server removes them when someone saves the form:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RichEditor;
use Halogen\RichContent\RichContentExtension;

RichEditor::make($product->description)->nullable()->extensions(
    RichContentExtension::make('callouts')
        ->element('aside', 'data-tone')
        ->node('callout', 'tone'),
),
```

`element` takes an HTML element with its attributes. `node` takes a JSON node, and `mark` takes a mark.

Then register the extension under the same name in your panel's [asset module](../customization/custom-components.md). The file you load exports a list of TipTap extensions as its default:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenEditorExtensions } from '@halogenhq/core/registry';

registerHalogenEditorExtensions('callouts', () => import('./halogen/callouts'));
```

If the name isn't registered, the editor works without the extension and logs an error in the browser's console.

## Rendering the text

To show the text on your site or in an email, create a renderer with `RichContentRenderer::make` and pass the text to its `toHtml` method.

If the text has merge tags, fill them in using `mergeTagsUsing`. Your function receives the name of each tag and returns its text, or `null` if it has none:

```php title="app/Mail/OrderMessage.php"
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Support\Str;

public function content(): Content
{
    $message = RichContentRenderer::make()
        ->mergeTagsUsing(fn (string $tag): ?string => match ($tag) {
            'first_name' => Str::before((string) $this->order->customer?->name, ' '),
            'order_number' => $this->order->number,
            default => null,
        })
        ->toHtml($this->text);

    return new Content(htmlString: (string) $message);
}
```

The renderer checks the HTML again before it returns it, and escapes the text of each tag. A tag without a value shows its name in braces. The method takes a JSON document too.

A tag may also stand for HTML of your own, such as a table of the items in an order. Return an `Htmlable`, such as a view:

```php title="app/Mail/OrderItemsMessage.php"
use App\Models\Order;
use Illuminate\Contracts\Support\Htmlable;

/** The email's message, with the order's items as a view renders them. */
public function message(Order $order, string $text, Htmlable $items): Htmlable
{
    return RichContentRenderer::make()
        ->mergeTagsUsing(fn (string $tag): string|Htmlable|null => match ($tag) {
            'order_number' => $order->number,
            'items' => $items,
            default => null,
        })
        ->toHtml($text);
}
```

The renderer doesn't check or escape this HTML, so escape what you put in it, as a view does.

Give the renderer the same options as the editor that wrote the text, such as its blocks, colors and disk. It leaves out anything it doesn't know:

```php title="app/Storefront.php"
use App\Admin\Blocks\ProductCard;
use App\Models\Product;
use Halogen\Files\FileVisibility;
use Halogen\RichContent\RichContentExtension;
use Halogen\RichContent\TextColor;

/** The description's HTML, for the product's page on the store. */
public function description(Product $product): Htmlable
{
    return RichContentRenderer::make()
        ->customBlocks(ProductCard::class)
        ->textColors(TextColor::make('brand', '#3654d5', '#9aaef5'))
        ->linkProtocols('sms')
        ->extensions(RichContentExtension::make('callouts')->element('aside', 'data-tone')->node('callout', 'tone'))
        ->fileAttachmentsDisk('s3')
        ->fileAttachmentsVisibility(FileVisibility::Public)
        ->toHtml($product->description);
}
```

Each link has `rel="noopener noreferrer"`, and search engines follow it. If people outside your team write the text, replace that with `rel="ugc noopener noreferrer"` before you show it, which [tells Google](https://developers.google.com/search/docs/crawling-indexing/qualify-outbound-links) that your users added the link.

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) may show the HTML.

## Available methods

A rich editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `RichEditor::make` | Edit formatted text. |
| Toolbar | `toolbarButtons` | Choose the buttons. |
| Fewer buttons | `withoutToolbarButtons` | Remove buttons from the toolbar. |
| Menu | `ToolbarButtonGroup::make`, `icon`, `textualButtons` | Group buttons under one menu. |
| Floating toolbar | `floatingToolbar` | Show buttons beside the cursor. |
| Scrolling toolbar | `withoutStickyToolbar` | Let the toolbar scroll away. |
| Height | `minHeight`, `maxHeight` | Set where the editor starts and stops growing. |
| Length | `maxLength`, `minLength` | Limit the characters of the text. |
| Colors | `textColors`, `TextColor::make`, `label`, `TextColor::defaults` | Choose the text colors. |
| Links | `linkProtocols` | Allow other kinds of link. |
| Image types | `fileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `fileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Image storage | `fileAttachmentsDisk`, `fileAttachmentsDirectory` | Choose the disk and folder. |
| Image URLs | `fileAttachmentsVisibility` | Use public or signed URLs. |
| Resizing | `resizableImages` | Let the user resize images. |
| Deleted records | `withoutDeletingFilesWithRecord` | Keep images after their record. |
| Custom blocks | `customBlocks`, `CustomBlock` | Insert blocks of your own. |
| Mentions | `mentions` | Mention records with `@`. |
| Merge tags | `mergeTags` | Insert values to fill in later. |
| Collaboration | `collaborative` | Write together. |
| Extension | `extensions`, `RichContentExtension::make` | Add a TipTap extension. |
| Rendering | `RichContentRenderer::make`, `toHtml` | Turn stored text into HTML. |
| Tag values | `mergeTagsUsing` | Fill in the merge tags. |
