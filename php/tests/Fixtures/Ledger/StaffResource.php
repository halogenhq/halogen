<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;

/** @extends \Halogen\Resource<User> */
final class StaffResource extends Resource
{
    protected string $model = User::class;

    public function slug(): string
    {
        return 'staff';
    }

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function isRestorable(): bool
    {
        return true;
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->required(), TextInput::make($user->password)->password()->requiredOn(Operation::Create), TextInput::make($user->remember_token)]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name)]);
    }
}
