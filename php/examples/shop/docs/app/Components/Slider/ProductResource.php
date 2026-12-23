<?php

declare(strict_types=1);

namespace Docs\Components\Slider;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\CustomFilter;
use Halogen\Table\Indicator;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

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
        return Form::make([TextInput::make($product->name)->required()->maxLength(255)]);
    }

    // #region extending/custom-components/11
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ])->filters([
            CustomFilter::make('stock', 'StockSlider', StockBounds::class)
                ->props(['most' => 100])
                ->label('Stock')
                ->queryUsing(fn (Builder $products, StockBounds $bounds): Builder => $products->whereBetween('stock', [$bounds->min, $bounds->max]))
                ->indicatorsUsing(fn (StockBounds $bounds): array => [
                    Indicator::make("{$bounds->min} to {$bounds->max} units")->removable(),
                ]),
        ]);
    }
    // #endregion extending/custom-components/11
}
