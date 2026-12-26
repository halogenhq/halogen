<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/index/call-a-service
use App\Enums\OrderStatus;
use App\Jobs\RequestPickup;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class BookPickup extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'ship';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Processing])->save();
        RequestPickup::dispatch($record)->afterCommit();

        return ActionResult::success('Pickup requested.');
    }
}
// #endregion actions/index/call-a-service
