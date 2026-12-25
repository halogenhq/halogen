<?php

declare(strict_types=1);

namespace Docs\Imports;

use App\Admin\RelationManagers;
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

final class CustomerOrders extends RelationManagers\CustomerOrders
{
    // #region resources/exports/imports-3
    public function import(Columns $order): Importer
    {
        return Importer::make([
            ImportColumn::make($order->number)->requiredMapping(),
            ImportColumn::make($order->total)->requiredMapping(),
            ImportColumn::make($order->shipping_country)->requiredMapping(),
            ImportColumn::make($order->placed_at)->requiredMapping(),
        ]);
    }
    // #endregion resources/exports/imports-3
}
