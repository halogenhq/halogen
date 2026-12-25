<?php

declare(strict_types=1);

namespace Docs\Results;

// #region actions/results-and-undo/outcomes
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Notification;
use Halogen\Schema\Status;

/** @extends Action<Order> */
final class CheckParcel extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function handle(Order $order): ActionResult
    {
        return match ($order->status) {
            OrderStatus::Pending => ActionResult::danger("The payment hasn't cleared yet."),
            OrderStatus::Shipped => ActionResult::notify(
                Notification::make('The parcel is already on its way.')->status(Status::Info),
            ),
            default => ActionResult::none(),
        };
    }
}
// #endregion actions/results-and-undo/outcomes
