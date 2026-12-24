<?php

declare(strict_types=1);

namespace Docs\Plugins\Reading;

// #region reference/panel-methods/records
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Gate;

final class PendingOrders
{
    /** @return Collection<int, Order> The pending orders that the user may see. */
    public function __invoke(OrderResource $orders): Collection
    {
        Gate::authorize('viewAny', Order::class);

        return $orders->scopedQuery()->where('status', OrderStatus::Pending)->get();
    }
}
// #endregion reference/panel-methods/records
