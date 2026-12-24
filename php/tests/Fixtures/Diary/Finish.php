<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\Stage;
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
        return $action->requiresVersion();
    }

    public function handle(Model $repair, Input $input): null
    {
        $repair->update(['stage' => Stage::Done]);

        return null;
    }
}
