<?php

declare(strict_types=1);

namespace Docs\QueuedActions;

use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Illuminate\Support\Facades\Storage;

/** @extends PageAction<NoInput> */
final class BackUpOrders extends PageAction
{
    public function ability(): string
    {
        return 'view-panel';
    }

    // #region actions/queued-actions/queue
    public function definition(Definition $action): Definition
    {
        return $action->queue('backups')
            ->timeout(6 * 60 * 60)
            ->withoutOverlapping();
    }
    // #endregion actions/queued-actions/queue

    public function handle(Input $input): ActionResult
    {
        Storage::put('backups/orders.json', Order::query()->get()->toJson());

        return ActionResult::success('The orders are backed up.');
    }
}
