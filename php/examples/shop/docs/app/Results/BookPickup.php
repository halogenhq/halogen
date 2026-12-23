<?php

declare(strict_types=1);

namespace Docs\Results;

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

    // #region actions/results-and-undo/redirects
    public function handle(Model $record, Input $input): ActionResult
    {
        return ActionResult::success('Pickup booked.')
            ->redirectExternal("https://carrier.example/track/{$record->number}")
            ->openInNewTab();
    }
    // #endregion actions/results-and-undo/redirects
}
