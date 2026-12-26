<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/** @extends Action<Lesson, NoInput> */
final class Finish extends Action
{
    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Lesson $record): ActionResult
    {
        $record->update(['done' => true]);

        return ActionResult::success('Finished.');
    }
}
