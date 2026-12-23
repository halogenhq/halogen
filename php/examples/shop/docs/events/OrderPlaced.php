<?php

declare(strict_types=1);

namespace App\Events;

// #region panels/realtime/live-data-2
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;

/** A customer placed an order at the storefront's checkout. */
final readonly class OrderPlaced implements ShouldBroadcast
{
    public function __construct(public int $orderId) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel('storefront.orders');
    }
}
// #endregion panels/realtime/live-data-2
