<?php

declare(strict_types=1);

namespace Docs\Navigation\UserMenu;

// #region panels/navigation/user-menu-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

final class CancelUnpaidOrders extends PageAction
{
    public function ability(): string
    {
        return 'cancelUnpaid';
    }

    public function abilityModel(): string
    {
        return Order::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Cancel unpaid orders')
            ->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('Cancel orders pending for more than 7 days.');
    }

    public function handle(Input $input): ActionResult
    {
        $count = Order::query()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subWeek())
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Orders cancelled: {$count}");
    }
}
// #endregion panels/navigation/user-menu-1
