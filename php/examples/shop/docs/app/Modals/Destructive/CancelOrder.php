<?php

declare(strict_types=1);

namespace Docs\Modals\Destructive;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Color;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    // #region actions/modals/destructive
    public function definition(Definition $action): Definition
    {
        return $action->color(Color::Danger)
            ->requiresConfirmation()
            ->destructive();
    }
    // #endregion actions/modals/destructive

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.');
    }
}
