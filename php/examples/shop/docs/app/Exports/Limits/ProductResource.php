<?php

declare(strict_types=1);

namespace Docs\Exports\Limits;

use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exporting/limits
    public function export(Columns $product): Exporter
    {
        return Exporter::make()->maxRows(10_000)->timeout(120);
    }
    // #endregion resources/exporting/limits
}
