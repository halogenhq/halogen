<?php

declare(strict_types=1);

namespace Docs\Exports\Unselected;

use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exporting/selection
    public function export(Columns $product): Exporter
    {
        return Exporter::make()->withoutDefaultSelection();
    }
    // #endregion resources/exporting/selection

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->sku)->label('SKU'),
            TextColumn::make($product->price)->money('USD'),
            TextColumn::make($product->stock)->numeric(0),
        ]);
    }
}
