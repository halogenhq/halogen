<?php

declare(strict_types=1);

namespace Docs\Exports\Formulas;

use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exporting/formulas
    public function export(Columns $product): Exporter
    {
        return Exporter::make([
            ExportColumn::make($product->sku)
                ->label('SKU')
                ->withoutFormulaInjectionProtection(),
        ]);
    }
    // #endregion resources/exporting/formulas
}
