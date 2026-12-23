<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Course, NoInput> */
final class Reopen extends Action
{
    protected string $model = Course::class;

    public function definition(Definition $action): Definition
    {
        return $action->visibleUsing(fn (Course $course): bool => $course->stage === 'closed');
    }

    /** The chief alone. */
    public function ability(): string
    {
        return 'forceDelete';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->update(['stage' => 'open']);

        return ActionResult::success('Open again.');
    }
}
