<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** @extends Action<User, ChangeRoleInput> */
final class ChangeRole extends Action
{
    public function ability(): string
    {
        return 'changeRole';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Change role'))
            ->pastLabel(__('Changed their role'))
            ->icon(Icon::ShieldUser)
            ->schema(ChangeRoleInput::class, fn (Columns $input): array => [Select::enum($input->role)->required()])
            ->fillUsing(fn (User $member): ChangeRoleInput => new ChangeRoleInput($member->role))
            ->modalHeading(__('Change their role'))
            ->modalSubmitActionLabel(__('Change role'))
            ->modalIcon(Icon::ShieldUser)
            ->modalWidth(Width::Md)
            ->requiresPasswordConfirmation();
    }

    public function handle(User $user, ChangeRoleInput $input): ActionResult
    {
        abort_if($user->role === $input->role, 409, __(':name already has this role', ['name' => $user->name]));
        $user->forceFill(['role' => $input->role])->save();

        return ActionResult::success(__('Role changed'));
    }
}
