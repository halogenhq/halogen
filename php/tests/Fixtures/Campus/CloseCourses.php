<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Academy\Course;

/** @extends BulkAction<Course, NoInput> */
final class CloseCourses extends BulkAction
{
    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Course $record): void
    {
        $record->update(['stage' => 'closed']);
    }
}
