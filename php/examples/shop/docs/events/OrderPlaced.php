<?php

declare(strict_types=1);

namespace App\Events;

// #region panels/realtime/live-data-2
use App\Models\Order;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Foundation\Events\Dispatchable;

final class OrderPlaced implements ShouldBroadcast
{
    use Dispatchable;

    public function __construct(private readonly Order $order) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel('storefront.orders');
    }

    /** @return array{order_id: int} */
    public function broadcastWith(): array
    {
        return ['order_id' => $this->order->id];
    }
}
// #endregion panels/realtime/live-data-2
