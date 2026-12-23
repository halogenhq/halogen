<?php

declare(strict_types=1);

namespace Docs\Widgets\Actions;

// #region widgets/dashboards/7
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;

final class CancelUnpaidOrders extends PageAction
{
    public function ability(): string
    {
        return 'view-revenue';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Cancel unpaid orders')
            ->icon(Icon::CircleX)
            ->requiresConfirmation()
            ->modalDescription('Orders still pending after 7 days are cancelled.');
    }

    public function handle(Input $input): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subDays(7))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("{$count} orders cancelled.");
    }
}
// #endregion widgets/dashboards/7
