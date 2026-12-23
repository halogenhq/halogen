<?php

declare(strict_types=1);

namespace Docs\Pages\Unpaid;

// #region resources/pages/1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/**
 * Cancels the orders whose payment hasn't cleared in two weeks.
 *
 * @extends ResourceAction<Order, NoInput>
 */
final class CancelUnpaidOrders extends ResourceAction
{
    protected string $model = Order::class;

    public function __construct(private readonly OrderResource $orders) {}

    public function ability(): string
    {
        return 'cancelUnpaid';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Cancel unpaid orders')->icon(Icon::CircleX)->requiresConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        $count = $this->orders->scopedQuery()
            ->where('status', OrderStatus::Pending)
            ->where('placed_at', '<', now()->subWeeks(2))
            ->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("Cancelled {$count} unpaid orders.");
    }
}
// #endregion resources/pages/1
