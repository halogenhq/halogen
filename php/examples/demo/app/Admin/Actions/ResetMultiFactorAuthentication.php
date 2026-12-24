<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * Helps a colleague who lost their device and recovery codes.
 *
 * @extends Action<User, NoInput>
 */
final class ResetMultiFactorAuthentication extends Action
{
    protected string $model = User::class;

    public function ability(): string
    {
        return 'resetMultiFactorAuthentication';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Reset two-factor authentication'))
            ->pastLabel(__('Reset their two-factor authentication'))
            ->icon(Icon::ShieldOff)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription(__('They set it up again at their next login'))
            ->visibleUsing(fn (User $member): bool => $member->hasSecondFactor());
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->resetMultiFactorAuthentication();

        return ActionResult::success(__("Two-factor authentication reset for :name", ['name' => $record->name]));
    }
}
