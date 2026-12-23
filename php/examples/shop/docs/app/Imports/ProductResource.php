<?php

declare(strict_types=1);

namespace Docs\Imports;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    // #region resources/exports/imports-2
    /** The supplier's price list, which writes `1.299,50` for 1,299.50. */
    public function import(Columns $product): Importer
    {
        return Importer::make([
            ImportColumn::make($product->sku)
                ->label('SKU')
                ->requiredMapping()
                ->guess('Item number'),
            ImportColumn::make($product->price)
                ->castUsing(fn (string $cell): string => strtr($cell, ['.' => '', ',' => '.'])),
            ImportColumn::make($product->stock)
                ->guess('Available', 'Qty')
                ->ignoreBlankState(),
        ])
            ->resolveRecord($product->sku)
            ->updateOnly()
            ->headerOffset(2);
    }
    // #endregion resources/exports/imports-2

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->slug)->required()->unique(),
            TextInput::make($product->sku)->label('SKU')->required()->unique(),
            TextInput::make($product->price)->required()->minValue(0),
            TextInput::make($product->stock)->minValue(0)->default(0),
            Select::relationship($product->category->name)->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
