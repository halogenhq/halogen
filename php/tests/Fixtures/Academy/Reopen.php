<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/** @extends Action<Course, NoInput> */
final class Reopen extends Action
{
    public function definition(Definition $action): Definition
    {
        return $action->visibleUsing(fn (Course $course): bool => $course->stage === 'closed');
    }

    /** The chief alone. */
    public function ability(): string
    {
        return 'forceDelete';
    }

    public function handle(Course $record): ActionResult
    {
        $record->update(['stage' => 'open']);

        return ActionResult::success('Open again.');
    }
}
