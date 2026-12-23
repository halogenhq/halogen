<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Repair, Input> */
final class Finish extends Action
{
    protected string $model = Repair::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        $record->update(['stage' => Stage::Done]);

        return null;
    }
}
