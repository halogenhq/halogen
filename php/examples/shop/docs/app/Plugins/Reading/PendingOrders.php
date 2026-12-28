<?php

declare(strict_types=1);

namespace Docs\Plugins\Reading;

// #region reference/panel-methods/records
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Records\RecordValues;
use Halogen\Records\UserRecords;
use Illuminate\Container\Attributes\CurrentUser;

final class PendingOrders
{
    /** @return list<string> The keys of the pending orders that the user may see. */
    public function __invoke(#[CurrentUser] User $user): array
    {
        $page = UserRecords::of(OrderResource::class, $user)->list(tab: 'pending');

        return array_map(fn (RecordValues $order): string => $order->key, $page->records);
    }
}
// #endregion reference/panel-methods/records
