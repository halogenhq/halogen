<?php

declare(strict_types=1);

namespace Docs\Policies\Reuse;

// #region users-and-access/policies/reuse
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class ClearNotes extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['notes' => null])->save();

        return ActionResult::success('The notes are gone.');
    }
}
// #endregion users-and-access/policies/reuse
