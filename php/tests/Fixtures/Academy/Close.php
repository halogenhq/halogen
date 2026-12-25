<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/** @extends Action<Course, NoInput> */
final class Close extends Action
{
    public function definition(Definition $action): Definition
    {
        return $action->visibleUsing(fn (Course $course): bool => $course->stage !== 'closed');
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Course $record): ActionResult
    {
        $record->update(['stage' => 'closed']);

        return ActionResult::success('Closed.')->undo(Reopen::class);
    }
}
