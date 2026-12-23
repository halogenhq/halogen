<?php

declare(strict_types=1);

namespace Docs\Notifications;

use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Status;

final class Messages
{
    public static function offerShipping(Order $order): void
    {
        // #region panels/notifications/reference-10
        Notification::make("Order #{$order->number} created")
            ->status(Status::Success)
            ->actions([
                NotificationAction::make('Ship now')
                    ->button()
                    ->runUrl(OrderResource::runUrl($order, MarkAsShipped::class))
                    ->close(),
            ])
            ->send();
        // #endregion panels/notifications/reference-10
    }

    public static function paymentCleared(Order $order): void
    {
        // #region actions/results/2
        Notification::make("Order #{$order->number} is paid")
            ->status(Status::Success)
            ->actions([
                NotificationAction::make('Mark as shipped')
                    ->button()
                    ->runUrl(OrderResource::runUrl($order, MarkAsShipped::class))
                    ->close(),
            ])
            ->send();
        // #endregion actions/results/2
    }
}
