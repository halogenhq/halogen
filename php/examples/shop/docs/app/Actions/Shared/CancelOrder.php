<?php

declare(strict_types=1);

namespace Docs\Actions\Shared;

// #region actions/index/write-an-action-4
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.');
    }
}
// #endregion actions/index/write-an-action-4
