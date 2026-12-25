<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\Stage;

/** @extends BulkAction<Repair> */
final class FinishSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresVersion();
    }

    public function handle(Repair $repair): void
    {
        $repair->update(['stage' => Stage::Done]);
    }
}
