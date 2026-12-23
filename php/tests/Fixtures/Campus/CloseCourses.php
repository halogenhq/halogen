<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Academy\Course;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Course, NoInput> */
final class CloseCourses extends BulkAction
{
    protected string $model = Course::class;

    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): void
    {
        $record->update(['stage' => 'closed']);
    }
}
