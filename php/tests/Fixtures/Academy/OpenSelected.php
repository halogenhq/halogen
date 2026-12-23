<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Course> */
final class OpenSelected extends BulkAction
{
    protected string $model = Course::class;

    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): void
    {
        $record->update(['stage' => 'open']);
    }
}
