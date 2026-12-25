<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;

/** @extends Action<Patron> */
final class Promote extends Action
{
    public function ability(): string
    {
        return 'open-lounge';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresPasswordConfirmation();
    }

    public function handle(Patron $record): ActionResult
    {
        return ActionResult::success("Promoted {$record->name}.");
    }
}
