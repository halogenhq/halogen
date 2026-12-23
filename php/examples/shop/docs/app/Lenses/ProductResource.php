<?php

declare(strict_types=1);

namespace Docs\Lenses;

// #region resources/lenses/1
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Lens;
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

    public function lenses(Columns $product): array
    {
        return [
            Lens::make('low-stock')
                ->label('To restock')
                ->icon(Icon::PackageMinus)
                ->table(fn (): Table => Table::make([
                    TextColumn::make($product->name)->description($product->sku)->searchable(),
                    TextColumn::relationship($product->category->name)->label('Category'),
                    TextColumn::make($product->stock)->numeric(0)->sortable(),
                ])->defaultSort($product->stock))
                ->queryUsing(fn (Builder $query) => $query
                    ->where('status', ProductStatus::Active)
                    ->where('stock', '<', 10)),
        ];
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->stock)->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
// #endregion resources/lenses/1
