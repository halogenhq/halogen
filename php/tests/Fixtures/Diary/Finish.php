<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\Stage;

/** @extends Action<Repair, Input> */
final class Finish extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresVersion();
    }

    public function handle(Repair $repair): null
    {
        $repair->update(['stage' => Stage::Done]);

        return null;
    }
}
