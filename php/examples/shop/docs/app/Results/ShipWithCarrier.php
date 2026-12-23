<?php

declare(strict_types=1);

namespace Docs\Results;

use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\Step;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class ShipWithCarrier extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'ship';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        // #region actions/results/4
        return ActionResult::partial(
            completed: [Step::make('Charged the card')],
            incomplete: [Step::make('Printed the shipping label')->reason("The carrier's service is down")],
        );
        // #endregion actions/results/4
    }
}
