<?php

declare(strict_types=1);

namespace Docs\BulkActions\Titles;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Order> */
final class MarkSelectedAsShipped extends BulkAction
{
    protected string $model = Order::class;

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

    public function handle(Model $record, Input $input): void
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
