<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CodeEditor;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\Language;
use Halogen\Table\IconColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    // The letters and numbers of any alphabet, as the slug that follows the name writes them.
    private const string SLUG = '^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$';

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->slug)
                ->deriveFrom($product->name, Derive::Slug)
                ->required()
                ->maxLength(255)
                ->regex(self::SLUG)
                ->unique(),
            ToggleButtons::enum($product->status)
                ->colors(ProductStatus::colors())
                ->icons(ProductStatus::icons())
                ->default(ProductStatus::Draft)
                ->grouped(),
            Toggle::make($product->featured)->helperText("Shown on the store's home page."),
            TextInput::make($product->price)->prefix('$')->required()->minValue(0)->moneyMask(),
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
            TextInput::make($product->stock)->minValue(0)->default(0)->suffix('units'),
            TreeSelect::relationship($product->category->name, $product->category->parent_id)->label('Category')->required(),
            Select::belongsToMany($product->tags->name)->preload()->pivotData(['curated' => true]),
            TextInput::make($product->sale_price)->prefix('$')->nullable()->minValue(0),
            DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->label('Runs')->minutesStep(15),
            KeyValue::make($product->specifications)
                ->keyLabel('Specification')
                ->keyPlaceholder('Weight')
                ->valuePlaceholder('250 g')
                ->columnSpanFull(),
            CodeEditor::make($product->structured_data)
                ->label('Structured data')
                ->language(Language::Json)
                ->nullable()
                ->helperText('JSON-LD that the product page adds to its own.')
                ->columnSpanFull(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
            TextColumn::make($product->sku)->label('SKU')->searchable()->toggleable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric()->suffix(' units')->sortable(),
            TextColumn::make($product->status)
                ->badge()
                ->labels(ProductStatus::labels())
                ->colors(ProductStatus::colors())
                ->sortable(),
            IconColumn::boolean($product->featured),
        ])->filters([
            SelectFilter::enum($product->status),
            SelectFilter::relationship($product->category->name)->label('Category'),
        ]);
    }
}
