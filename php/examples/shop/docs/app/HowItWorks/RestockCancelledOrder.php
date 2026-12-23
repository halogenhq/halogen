<?php

declare(strict_types=1);

namespace Docs\HowItWorks;

// #region getting-started/how-it-works/writes-2
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Events\RecordUpdated;

final class RestockCancelledOrder
{
    public function handle(RecordUpdated $event): void
    {
        $order = $event->record;
        if (! $order instanceof Order || ! isset($event->changes['status']) || $order->status !== OrderStatus::Cancelled) {
            return;
        }

        foreach ($order->items as $item) {
            $item->product?->increment('stock', $item->quantity);
        }
    }
}
// #endregion getting-started/how-it-works/writes-2
