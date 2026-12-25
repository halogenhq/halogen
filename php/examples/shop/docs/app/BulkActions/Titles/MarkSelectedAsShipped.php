<?php

declare(strict_types=1);

namespace Docs\BulkActions\Titles;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends BulkAction<Order> */
final class MarkSelectedAsShipped extends BulkAction
{
    public function ability(): string
    {
        return 'ship';
    }

    // #region actions/bulk-actions/titles
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)
            ->successNotificationTitle('The carrier has every order')
            ->failureNotificationTitle('Some orders stayed behind');
    }
    // #endregion actions/bulk-actions/titles

    public function handle(Order $order): void
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
