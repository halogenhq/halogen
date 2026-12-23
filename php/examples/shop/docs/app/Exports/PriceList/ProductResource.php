<?php

declare(strict_types=1);

namespace Docs\Exports\PriceList;

// #region resources/exports/9
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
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

    public function export(Columns $product): Exporter
    {
        return Exporter::make([
            ExportColumn::make($product->price)->formatUsing(
                fn (string $price, PriceListOptions $options): string => number_format((float) $price * (100 - $options->discount) / 100, 2, '.', ''),
            ),
        ])->options(PriceListOptions::class, fn (Columns $options): array => [
            TextInput::make($options->discount)
                ->suffix('%')
                ->required()
                ->minValue(0)
                ->maxValue(50)
                ->default(0),
        ]);
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->price)->money('USD'),
        ]);
    }
}
// #endregion resources/exports/9
