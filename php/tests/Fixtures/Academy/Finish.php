<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Lesson, NoInput> */
final class Finish extends Action
{
    protected string $model = Lesson::class;

    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->update(['done' => true]);

        return ActionResult::success('Finished.');
    }
}
