<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/** @extends Action<Course, NoInput> */
final class Open extends Action
{
    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Course $record): ActionResult
    {
        $record->update(['stage' => 'open', 'invite_code' => 'secret-code']);

        return ActionResult::success('Opened.');
    }
}
