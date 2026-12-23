<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<User, ChangeRoleInput> */
final class ChangeRole extends Action
{
    protected string $model = User::class;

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
            ->modalDescription(__('Their role decides what they can open and change in the panel.'))
            ->modalSubmitActionLabel(__('Change role'))
            ->modalIcon(Icon::ShieldUser)
            ->modalWidth(Width::Md)
            ->requiresPasswordConfirmation();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        abort_if($record->role === $input->role, 409, __(':name already has this role.', ['name' => $record->name]));
        $record->forceFill(['role' => $input->role])->save();

        return ActionResult::success(__('Role changed.'));
    }
}
