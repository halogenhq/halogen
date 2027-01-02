<?php

declare(strict_types=1);

namespace Docs\Relations\Header;

// #region resources/managing-relationships/owner-actions
use App\Enums\OrderStatus;
use App\Models\Customer;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;

/** @extends Action<Customer> */
final class CancelOpenOrders extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(Customer $customer): ActionResult
    {
        $count = $customer->openOrders()->update(['status' => OrderStatus::Cancelled]);

        return ActionResult::success("{$count} orders cancelled.");
    }
}
// #endregion resources/managing-relationships/owner-actions
