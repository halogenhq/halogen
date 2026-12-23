<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/placing-actions/2
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Order> */
final class CancelStaleOrders extends ResourceAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'cancelStale';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Clock)
            ->requiresConfirmation()
            ->modalDescription('Pending orders placed more than 30 days ago are cancelled.');
    }

    public function handle(Input $input): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subDays(30))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Cancelled {$count} stale orders.");
    }
}
// #endregion actions/placing-actions/2
