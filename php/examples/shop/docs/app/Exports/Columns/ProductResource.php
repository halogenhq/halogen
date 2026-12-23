<?php

declare(strict_types=1);

namespace Docs\Exports\Columns;

use App\Enums\ProductStatus;
use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exports/2
    public function export(Columns $product): Exporter
    {
        return Exporter::make([
            ExportColumn::make($product->sku)->label('SKU'),
            ExportColumn::relationship($product->category->name)->label('Category'),
            ExportColumn::make($product->price)->prefix('$'),
            ExportColumn::make($product->status)->formatUsing(
                fn (string $status): string => strtoupper(ProductStatus::from($status)->name),
            ),
            ExportColumn::sum($product->orderItems->quantity)->label('Units sold'),
            ExportColumn::make($product->description)->limit(200),
        ]);
    }
    // #endregion resources/exports/2
}
