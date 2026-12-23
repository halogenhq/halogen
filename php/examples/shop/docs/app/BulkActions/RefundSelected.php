<?php

declare(strict_types=1);

namespace Docs\BulkActions;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Order> */
final class RefundSelected extends BulkAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'refund';
    }

    // #region actions/bulk-actions/skip
    public function handle(Model $record, Input $input): void
    {
        if ($record->status === OrderStatus::Pending) {
            throw new Skip('waiting for payment');
        }
        if ((float) $record->total === 0.0) {
            throw new Fail('nothing to refund');
        }

        $record->forceFill(['status' => OrderStatus::Cancelled])->save();
    }
    // #endregion actions/bulk-actions/skip
}
