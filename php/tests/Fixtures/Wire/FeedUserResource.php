<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;

/** @extends \Halogen\Resource<User> */
final class FeedUserResource extends Resource
{
    protected string $model = User::class;

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function form(Columns $user): Form
    {
        return Form::make([
            TextInput::make($user->name)->required(),
            TextInput::make($user->email)->email()->required(),
            TextInput::make($user->password)->password(),
        ]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name)]);
    }

    public function api(Columns $user): ApiAccess
    {
        return ApiAccess::read();
    }

    public function ai(Columns $user): AiAccess
    {
        return AiAccess::read();
    }
}
