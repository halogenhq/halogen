<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\CustomColor;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;

/** @extends \Halogen\Resource<User> */
final class TealResource extends Resource
{
    protected string $model = User::class;

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->hintColor(new CustomColor('teal'))]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name)]);
    }
}
