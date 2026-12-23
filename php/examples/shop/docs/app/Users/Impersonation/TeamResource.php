<?php

declare(strict_types=1);

namespace Docs\Users\Impersonation;

// #region users-and-access/impersonation/2
use App\Models\User;
use Halogen\Action\EditAction;
use Halogen\Action\ImpersonateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<User> */
final class TeamResource extends Resource
{
    protected string $model = User::class;

    public function slug(): string
    {
        return 'team';
    }

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->required()->maxLength(255)]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            TextColumn::make($user->name)->searchable(),
            TextColumn::make($user->email),
        ])->recordActions([EditAction::make(), ImpersonateAction::make()]);
    }
}
// #endregion users-and-access/impersonation/2
