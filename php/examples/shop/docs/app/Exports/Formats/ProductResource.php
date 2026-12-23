<?php

declare(strict_types=1);

namespace Docs\Exports\Formats;

use Docs\Exports;
use Docs\Exports\JsonLines;
use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exports/5
    public function export(Columns $product): Exporter
    {
        return Exporter::make()->formats(new Csv, new JsonLines);
    }
    // #endregion resources/exports/5
}
