<?php

declare(strict_types=1);

namespace Docs\Users\Factors;

// #region users-and-access/mfa/5
use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<User> */
final class ResetSecondFactors extends Action
{
    protected string $model = User::class;

    public function ability(): string
    {
        return 'resetSecondFactors';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->resetMultiFactorAuthentication();

        return ActionResult::success("{$record->name} logs in with their password alone.");
    }
}
// #endregion users-and-access/mfa/5
