<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;

/** @extends PageAction<NoInput> */
final class Recount extends PageAction
{
    public function ability(): string
    {
        return 'see-stock';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success(Order::query()->count().' on the shelf.');
    }
}
