<?php

declare(strict_types=1);

namespace Docs\Labels;

// #region resources/labels-and-urls/1
use App\Models\User;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<User> */
final class UserResource extends Resource
{
    protected string $model = User::class;

    public function slug(): string
    {
        return 'team';
    }

    public function modelLabel(): string
    {
        return 'team member';
    }

    public function pluralModelLabel(): string
    {
        return 'team';
    }

    public function navigationLabel(): string
    {
        return 'Team';
    }

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function form(Columns $user): Form
    {
        return Form::make([
            TextInput::make($user->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            TextColumn::make($user->name)->sortable()->searchable(),
        ]);
    }
}
// #endregion resources/labels-and-urls/1
