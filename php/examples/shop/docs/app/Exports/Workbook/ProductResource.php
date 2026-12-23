<?php

declare(strict_types=1);

namespace Docs\Exports\Workbook;

use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exports/3
    public function export(Columns $product): Exporter
    {
        return Exporter::make()->formats(new Xlsx, new Csv);
    }
    // #endregion resources/exports/3

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
