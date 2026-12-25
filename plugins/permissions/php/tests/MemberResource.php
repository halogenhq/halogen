<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Member> */
final class MemberResource extends Resource
{
    protected string $model = Member::class;

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $record): Form
    {
        return Form::make([TextInput::make($record->name)->required()]);
    }

    public function table(Columns $record): Table
    {
        return Table::make([TextColumn::make($record->name)->searchable()]);
    }
}
