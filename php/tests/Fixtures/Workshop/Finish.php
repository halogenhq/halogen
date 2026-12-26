<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;

/** @extends Action<Repair, Input> */
final class Finish extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Repair $record): null
    {
        $record->update(['stage' => Stage::Done]);

        return null;
    }
}
