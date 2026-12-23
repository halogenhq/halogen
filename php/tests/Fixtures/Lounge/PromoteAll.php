<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Patron> */
final class PromoteAll extends BulkAction
{
    protected string $model = Patron::class;

    public function ability(): string
    {
        return 'open-lounge';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresPasswordConfirmation();
    }

    public function handle(Model $record, Input $input): void {}
}
