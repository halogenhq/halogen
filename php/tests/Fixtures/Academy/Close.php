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
final class Close extends Action
{
    protected string $model = Course::class;

    public function definition(Definition $action): Definition
    {
        return $action->visibleUsing(fn (Course $course): bool => $course->stage !== 'closed');
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->update(['stage' => 'closed']);

        return ActionResult::success('Closed.')->undo(Reopen::class);
    }
}
