<?php

declare(strict_types=1);

namespace Docs\Labels;

// #region resources/labels-and-urls/linking-3
use App\Models\Order;

final class WarehouseLinks
{
    /** @return array<string, string> */
    public function to(Order $order): array
    {
        return [
            'list' => route('halogen.warehouse.orders.index'),
            'create' => route('halogen.warehouse.orders.create'),
            'view' => route('halogen.warehouse.orders.show', ['record' => $order]),
            'edit' => route('halogen.warehouse.orders.edit', ['record' => $order]),
        ];
    }
}
// #endregion resources/labels-and-urls/linking-3
