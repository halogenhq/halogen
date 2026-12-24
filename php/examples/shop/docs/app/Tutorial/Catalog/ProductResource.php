<?php

declare(strict_types=1);

namespace Docs\Tutorial\Catalog;

// #region getting-started/tutorial/products-9
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Group;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Schema\RichEditorTool;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    protected string $model = Product::class;

    // The letters and numbers of any alphabet, with single hyphens between them.
    private const string SLUG = '^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$';

    public function navigationIcon(): Icon
    {
        return Icon::Package;
    }

    public function navigationGroup(): string
    {
        return 'Catalog';
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Group::make()->schema([
                    Section::make('Details')->columns(2)->schema([
                        TextInput::make($product->name)->required()->maxLength(255),
                        TextInput::make($product->slug)
                            ->deriveFrom($product->name, Derive::Slug)
                            ->required()
                            ->maxLength(255)
                            ->regex(self::SLUG)
                            ->unique(),
                        RichEditor::make($product->description)
                            ->nullable()
                            ->toolbarButtons([
                                [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                                [RichEditorTool::H2, RichEditorTool::H3, RichEditorTool::BulletList, RichEditorTool::OrderedList],
                                [RichEditorTool::Undo, RichEditorTool::Redo],
                            ])
                            ->columnSpanFull(),
                    ]),
                    Section::make('Pricing & inventory')->columns(3)->schema([
                        TextInput::make($product->price)->prefix('$')->required()->minValue(0)->moneyMask(),
                        TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
                        TextInput::make($product->stock)
                            ->minValue(0)
                            ->default(0)
                            ->suffix('units')
                            ->helperText('Reordered below 10 units.'),
                    ]),
                    Section::make('Media')->schema([
                        FileUpload::make($product->images)
                            ->hiddenLabel()
                            ->image()
                            ->disk('public')
                            ->directory('products')
                            ->reorderable()
                            ->maxFiles(8),
                    ]),
                ]),
                Group::make()->withoutGrow()->schema([
                    Section::make('Status')->schema([
                        ToggleButtons::enum($product->status)
                            ->colors(ProductStatus::colors())
                            ->icons(ProductStatus::icons())
                            ->default(ProductStatus::Draft)
                            ->grouped()
                            ->hiddenLabel(),
                        Toggle::make($product->featured)->helperText("Shown on the store's home page."),
                    ]),
                    Section::make('Organization')->schema([
                        TreeSelect::relationship($product->category->name, $product->category->parent_id)
                            ->label('Category')
                            ->required(),
                    ]),
                ]),
            ]),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric(0)->sortable(),
            TextColumn::make($product->status)
                ->badge()
                ->labels(ProductStatus::labels())
                ->colors(ProductStatus::colors())
                ->sortable(),
        ])->filters([
            SelectFilter::enum($product->status),
            SelectFilter::relationship($product->category->name)->label('Category'),
        ]);
    }
}
// #endregion getting-started/tutorial/products-9
