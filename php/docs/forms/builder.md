# Builder

Let your team build content from blocks, where each kind of block has its own fields.

## Introduction

A builder lets your team compose a list of blocks of different kinds. In this example, the page of a category is made of banners, texts and products. Pass each kind to the `blocks` method, with its name, its class and its fields:

```php title="app/Admin/CategoryResource.php" preview="A Page field holding a banner block and a product block, each with its own fields."
use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            Builder::make($category->page)->blocks([
                BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...)),
                BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
                BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
            ]),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
```

The button under the list opens a menu of the blocks, in the order of your code. If there is only one kind, the button adds it at once. The other examples on this page reuse these fields.

If every item has the same fields, use a [repeater](repeater.md). Like every field, a builder has methods for its [label, help and required mark](fields.md).

## Declaring the blocks

The column holds the blocks as JSON, so cast it to `array` in your model. The class of each kind implements `Input`, and its constructor has a parameter for each field of the form:

```php title="app/Admin/Items/ProductBlock.php"
use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

final readonly class ProductBlock implements Input
{
    public function __construct(public int $product_id, public ?string $note = null) {}

    /**
     * @param  Columns<self>  $block
     * @return list<Field>
     */
    public static function fields(Columns $block): array
    {
        return [
            Select::records($block->product_id, Product::class, fn (Columns $product) => $product->name)
                ->label('Product')
                ->required(),
            TextInput::make($block->note)->nullable(),
        ];
    }
}
```

```php title="app/Admin/Items/TextBlock.php"
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\MarkdownEditor;

final readonly class TextBlock implements Input
{
    public function __construct(public string $content) {}

    /**
     * @param  Columns<self>  $text
     * @return list<Field>
     */
    public static function fields(Columns $text): array
    {
        return [MarkdownEditor::make($text->content)->required()];
    }
}
```

```php title="app/Admin/Items/BannerBlock.php"
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\TextInput;

final readonly class BannerBlock implements Input
{
    public function __construct(
        public string $heading,
        public ?string $subheading = null,
        public ?string $image = null,
    ) {}

    /**
     * @param  Columns<self>  $banner
     * @return list<Field>
     */
    public static function fields(Columns $banner): array
    {
        return [
            TextInput::make($banner->heading)->required(),
            TextInput::make($banner->subheading)->nullable(),
            FileUpload::make($banner->image)->image()->disk('public'),
        ];
    }
}
```

The first argument of `BuilderBlock::make` is the name of the type. A product block chooses its record with `Select::records`, since a block has no relationship.

Each block is saved with its type and its data, such as `{"type": "text", "data": {"content": "..."}}`. Your site reads the list and shows each type in its own way.

:::warning
Don't rename a type once you have saved blocks of it. A saved block whose type isn't in the builder shows no fields, and nobody can save the form until they delete the block.
:::

The fields of a block follow the [same rules](repeater.md#what-an-item-may-hold) as those of a repeater's items. If a parameter of the class isn't in the form, it goes back to its default value.

## Arranging the fields

By default, the fields of a block are stacked. You may put them side by side using the `columns` method of the block:

```php title="app/Admin/CategoryResource.php" preview="A product block whose two fields sit side by side."
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))->columns(2),
]),
```

## Customizing the headings

### Changing the label and icon

By default, a block is named after its type, so `banner` reads "Banner". You may choose another name using the `label` method of the block, and give it an icon using `icon`:

```php title="app/Admin/CategoryResource.php" preview="Two blocks headed Featured product 1 and Text 2, each with an icon."
use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Schema\Icon;

Builder::make($category->page)->blocks([
    BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->icon(Icon::Image),
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...))->icon(Icon::Type),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))
        ->label('Featured product')
        ->icon(Icon::Package),
])->blockIcons(),
```

The icons always appear in the menu. To show them in the headings too, as here, call the `blockIcons` method of the builder.

### Showing blocks as they read

If your team mostly reads the blocks, you may show their values rather than their forms using `blockPreviews`:

```php title="app/Admin/CategoryResource.php" preview="A text block and a product block shown as plain values, each with a pencil button."
Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])->blockPreviews(),
```

The values look as they do on a View page, and the pencil opens the form of one block. If someone adds a block, or if a block has an error, its form is open at once.

## Customizing the menu

### Grouping the blocks

You may put the blocks under headings using the `group` method of each block:

```php title="app/Admin/CategoryResource.php" preview="An open menu with Banner and Text under Content, and Product under Catalog."
use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->group('Content'),
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...))->group('Content'),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))->group('Catalog'),
]),
```

Blocks without a group come first.

### Searching the blocks

You may add a search box to the menu using `searchable`. It finds blocks by their labels:

```php title="app/Admin/CategoryResource.php" preview="An open menu with a search box above Banner, Text and Product."
Builder::make($category->page)->blocks([
    BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...)),
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])->searchable(),
```

## Limiting the number of blocks

The `minItems` and `maxItems` methods limit the whole list. To limit one kind, call the `maxItems` method of its block. This page may have one banner:

```php title="app/Admin/CategoryResource.php" preview="An open menu where Banner is disabled, since the page already has one."
use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->maxItems(1),
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])
    ->minItems(1)
    ->maxItems(20),
```

Once a kind reaches its limit, the menu still shows it but your team can't choose it. If the list is full, or if every kind has reached its limit, the add button disappears.

Unlike a repeater, a builder starts empty even with a minimum.

By default, a list may hold 500 blocks when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. You may change this number using `maxItemsForProcessing`:

```php title="app/Admin/CategoryResource.php"
Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])->maxItemsForProcessing(1_000),
```

## Adding blocks

By default, the add button says "Add to" and the field's label. You may change this using `addActionLabel`. The `addBetween` method adds a button between every two blocks:

```php title="app/Admin/CategoryResource.php" preview="Two product blocks with a plus button between them and an Add a block button under them."
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])
    ->addActionLabel('Add a block')
    ->addBetween(),
```

## Moving, copying and deleting blocks

Your team may drag a block by its handle, press the buttons that move it up or down, or [move it from the keyboard](repeater.md#reordering-items). You may add more buttons to each block:

- `cloneable` adds a button that copies it. The copy appears right after the original.
- `requiresDeleteConfirmation` asks your team to confirm before a block is deleted.

This example uses both:

```php title="app/Admin/CategoryResource.php" preview="Two product blocks, each with buttons to move, copy and delete it."
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])
    ->cloneable()
    ->requiresDeleteConfirmation(),
```

You may also take buttons away. The `withoutAdding` method removes the add button, `withoutDeleting` the delete buttons and `withoutReordering` everything that moves a block. To remove only the buttons beside the handle, use `withoutReorderingButtons`. Your team may still edit what the blocks hold:

```php title="app/Admin/CategoryResource.php" preview="Two product blocks without any buttons."
Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])
    ->withoutAdding()
    ->withoutDeleting()
    ->withoutReordering(),
```

These methods only change the form. The server still accepts a list with other blocks, or in another order.

## Folding the blocks

You may let your team fold the blocks using `collapsible`. To start with all of them folded, use `collapsed` alone:

```php title="app/Admin/CategoryResource.php" preview="Two folded blocks, Text 1 and Product 2."
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;

Builder::make($category->page)->blocks([
    BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
    BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
])->collapsed(),
```

If there are two blocks or more, buttons above them fold and open all of them at once. A block opens by itself if one of its fields has an error.

## Available methods

A builder also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Builder | `Builder::make`, `blocks`, `BuilderBlock::make` | Edit blocks of different kinds. |
| Columns | `columns` on the block | Put the fields side by side. |
| Block label | `label`, `icon` on the block | Name a block and give it an icon. |
| Headings | `blockIcons` | Show each block's icon in its heading. |
| Previews | `blockPreviews` | Show the values until someone edits them. |
| Groups | `group` on the block | Put blocks under a heading in the menu. |
| Search | `searchable` | Search the menu. |
| Count | `minItems`, `maxItems` | Limit the list, or one kind of block. |
| Processing | `maxItemsForProcessing` | Limit the blocks that the server reads. |
| Add button | `addActionLabel` | Change the button's text. |
| Insert | `addBetween` | Add a block between two others. |
| Copy | `cloneable` | Copy a block. |
| Order | `withoutReordering`, `withoutReorderingButtons` | Keep the blocks in place, or move them by their handles alone. |
| Confirmation | `requiresDeleteConfirmation` | Ask before a block is deleted. |
| Fixed list | `withoutAdding`, `withoutDeleting` | Remove the add or delete buttons. |
| Folding | `collapsible`, `collapsed` | Fold the blocks. |
