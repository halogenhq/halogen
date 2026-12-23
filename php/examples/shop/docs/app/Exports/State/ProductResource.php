<?php

declare(strict_types=1);

namespace Docs\Exports\State;

use App\Models\Product;
use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exporting/state
    public function export(Columns $product): Exporter
    {
        return Exporter::make([
            ExportColumn::make($product->name),
            ExportColumn::make($product->stock)
                ->label('To order')
                ->stateUsing(fn (Product $product): int => max(0, 10 - $product->stock)),
            ExportColumn::relationship($product->tags->name)
                ->label('Tags')
                ->separator('; '),
        ]);
    }
    // #endregion resources/exporting/state
}
