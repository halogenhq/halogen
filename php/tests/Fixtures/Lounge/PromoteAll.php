<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;

/** @extends BulkAction<Patron> */
final class PromoteAll extends BulkAction
{
    public function ability(): string
    {
        return 'open-lounge';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresPasswordConfirmation();
    }

    public function handle(Patron $record): void {}
}
