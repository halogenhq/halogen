<?php

declare(strict_types=1);

namespace Docs\Realtime;

// #region panels/realtime/set-up-5
use App\Models\Order;
use App\Models\User;
use Halogen\Notification;
use Halogen\Schema\Status;

final class ShippingNews
{
    /** Tells the admin who took the order that it left the warehouse. */
    public static function shipped(Order $order, User $admin): void
    {
        Notification::make("Order #{$order->number} shipped")
            ->status(Status::Success)
            ->broadcast($admin);
    }
}
// #endregion panels/realtime/set-up-5
