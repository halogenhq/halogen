<?php

declare(strict_types=1);

namespace Docs\Queued;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Illuminate\Support\Facades\Artisan;

/** @extends PageAction<NoInput> */
final class BackUp extends PageAction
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
        Artisan::call('backup:run');

        return ActionResult::success('The backup is ready.');
    }
}
