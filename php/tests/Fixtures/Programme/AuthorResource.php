<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;

/** @extends \Halogen\Resource<User> */
final class AuthorResource extends Resource
{
    protected string $model = User::class;

    public function form(Columns $author): Form
    {
        return Form::make([TextInput::make($author->name)->required()]);
    }

    public function table(Columns $author): Table
    {
        return Table::make([TextColumn::make($author->name)]);
    }
}
