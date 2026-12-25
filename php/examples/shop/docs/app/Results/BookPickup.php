<?php

declare(strict_types=1);

namespace Docs\Results;

use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class BookPickup extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    // #region actions/results-and-undo/redirects
    public function handle(Order $order): ActionResult
    {
        return ActionResult::success('Pickup booked.')
            ->redirectExternal("https://carrier.example/track/{$order->number}")
            ->openInNewTab();
    }
    // #endregion actions/results-and-undo/redirects
}
