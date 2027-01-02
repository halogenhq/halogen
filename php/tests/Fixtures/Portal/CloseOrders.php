<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;

/** @extends PageAction<Input> */
final class CloseOrders extends PageAction
{
    public function ability(): string
    {
        return 'open-portal';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresPasswordConfirmation();
    }

    public function handle(): ActionResult
    {
        return ActionResult::success('Closed.');
    }
}
