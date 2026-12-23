<?php

declare(strict_types=1);

namespace Docs\Exports\Queued;

use Docs\Exports;
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exporting/queued
    public function export(Columns $product): Exporter
    {
        return Exporter::make()->queued()->fileDisk('exports');
    }
    // #endregion resources/exporting/queued
}
