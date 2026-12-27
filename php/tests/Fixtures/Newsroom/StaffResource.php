<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Editor> */
class StaffResource extends Resource
{
    protected string $model = Editor::class;

    public function slug(): string
    {
        return 'staff';
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function recordTitle(Columns $editor): Column
    {
        return $editor->name;
    }

    public function form(Columns $editor): Form
    {
        return Form::make([
            TextInput::make($editor->name)->required()->maxLength(120),
        ]);
    }

    public function table(Columns $editor): Table
    {
        return Table::make([
            TextColumn::make($editor->name),
            TextColumn::relationship($editor->articles->title)->searchable(),
            TextColumn::count($editor->articles)->sortable(),
            TextColumn::sum($editor->articles->position)->sortable(),
        ]);
    }
}
