<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;

/** @extends BulkAction<Course> */
final class OpenSelected extends BulkAction
{
    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Course $record): void
    {
        $record->update(['stage' => 'open']);
    }
}
