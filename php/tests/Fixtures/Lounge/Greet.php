<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;

/** @extends PageAction<Input> */
final class Greet extends PageAction
{
    public static int $runs = 0;

    public function ability(): string
    {
        return 'greet';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresPasswordConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        self::$runs++;

        return ActionResult::success('Hello.');
    }
}
