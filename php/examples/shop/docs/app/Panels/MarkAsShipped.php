<?php

declare(strict_types=1);

namespace Docs\Panels;

use App\Models\Order;
use Halogen\CurrentPanel;

final class MarkAsShipped
{
    // #region panels/index/multiple-panels-8
    public static function message(Order $order): string
    {
        return CurrentPanel::is('warehouse')
            ? "Order #{$order->number} is on its way to {$order->shipping_country}."
            : "Order #{$order->number} shipped.";
    }
    // #endregion panels/index/multiple-panels-8
}
