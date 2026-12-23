<?php

declare(strict_types=1);

namespace Docs\Pages\Catalog;

// #region tables/index/2
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->status)
                ->badge()
                ->labels(ProductStatus::labels())
                ->colors(ProductStatus::colors()),
        ])->filters([
            SelectFilter::enum($product->status),
        ]);
    }
}
// #endregion tables/index/2
