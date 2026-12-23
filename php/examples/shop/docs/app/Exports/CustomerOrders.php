<?php

declare(strict_types=1);

namespace Docs\Exports;

use Docs\Relations;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;

final class CustomerOrders extends Relations\CustomerOrders
{
    // #region resources/exports/8
    public function export(Columns $order): Exporter
    {
        return Exporter::make([
            ExportColumn::make($order->placed_at),
            ExportColumn::make($order->total),
        ]);
    }
    // #endregion resources/exports/8
}
