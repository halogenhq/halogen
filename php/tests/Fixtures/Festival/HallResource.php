<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Hall> */
final class HallResource extends Resource
{
    protected string $model = Hall::class;

    public function recordTitle(Columns $hall): Column
    {
        return $hall->name;
    }

    public function form(Columns $hall): Form
    {
        return Form::make([TextInput::make($hall->name)->required(), TextInput::make($hall->door_code)->required(), Toggle::make($hall->is_guarded)]);
    }

    public function table(Columns $hall): Table
    {
        return Table::make([TextColumn::make($hall->name)]);
    }
}
