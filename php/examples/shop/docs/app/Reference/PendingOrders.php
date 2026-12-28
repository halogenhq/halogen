<?php

declare(strict_types=1);

namespace Docs\Reference;

// #region reference/panel-methods/records
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Records\RecordValues;
use Halogen\Records\UserRecords;

final class PendingOrders
{
    /** @return list<string> The keys of the pending orders that the user may see. */
    public function for(User $user): array
    {
        $orders = UserRecords::of(OrderResource::class, $user, panel: 'admin');
        $page = $orders->list(tab: 'pending');

        return array_map(fn (RecordValues $order): string => $order->key, $page->records);
    }
}
// #endregion reference/panel-methods/records
