<?php

declare(strict_types=1);

namespace Docs\Reference;

// #region reference/panel-methods/records
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\User;
use Illuminate\Support\Facades\Gate;

final readonly class PendingOrders
{
    public function __construct(private OrderResource $orders) {}

    /** @return list<Order> The pending orders that the user may see. */
    public function for(User $user): array
    {
        $pending = $this->orders->scopedQuery()->where('status', OrderStatus::Pending)->get();

        return array_values($pending->filter(fn (Order $order): bool => Gate::forUser($user)->allows('view', $order))->all());
    }
}
// #endregion reference/panel-methods/records
