<?php

declare(strict_types=1);

namespace Docs\Results;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CheckParcel extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'view';
    }

    // #region actions/results-and-undo/outcomes
    public function handle(Model $record, Input $input): ActionResult
    {
        return match ($record->status) {
            OrderStatus::Pending => ActionResult::danger("The payment hasn't cleared yet."),
            OrderStatus::Shipped => ActionResult::notify(
                Notification::make('The parcel is already on its way.')->status(Status::Info),
            ),
            default => ActionResult::none(),
        };
    }
    // #endregion actions/results-and-undo/outcomes
}
