<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Patron> */
final class Promote extends Action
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

    public function handle(Model $record, Input $input): ActionResult
    {
        return ActionResult::success("Promoted {$record->name}.");
    }
}
