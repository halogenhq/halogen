<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Academy\Lesson;

/** @extends BulkAction<Lesson, NoInput> */
final class MarkLessons extends BulkAction
{
    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Lesson $record): void
    {
        $record->update(['done' => true]);
    }
}
