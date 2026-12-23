<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<User> */
final class UserResource extends Resource
{
    protected string $model = User::class;

    /** Those who left keep their posts and take no more. */
    public function query(Builder $query): Builder
    {
        return $query->where('role', '!=', 'former');
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->required()]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name), TextColumn::make($user->role)]);
    }
}
