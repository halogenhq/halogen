<?php

declare(strict_types=1);

namespace Docs\Nested;

// #region resources/nested-resources/url
use App\Models\Order;

final class ItemLinks
{
    public function to(Order $order): string
    {
        return OrderItemResource::indexUrl(parent: $order);
    }
}
// #endregion resources/nested-resources/url
