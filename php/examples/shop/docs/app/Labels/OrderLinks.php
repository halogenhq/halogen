<?php

declare(strict_types=1);

namespace Docs\Labels;

// #region resources/labels-and-urls/routes-2
use App\Admin\OrderResource;
use App\Models\Order;

final class OrderLinks
{
    /** @return array<string, string> */
    public function to(Order $order): array
    {
        return [
            'list' => OrderResource::indexUrl(),
            'pending' => OrderResource::indexUrl(['filter' => ['status' => 'pending']]),
            'create' => OrderResource::createUrl(),
            'view' => OrderResource::viewUrl($order),
            'edit' => OrderResource::editUrl($order),
        ];
    }
}
// #endregion resources/labels-and-urls/routes-2
