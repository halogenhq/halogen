<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Mechanic> */
final class MechanicResource extends Resource
{
    protected string $model = Mechanic::class;

    public function recordTitle(Columns $mechanic): Column
    {
        return $mechanic->name;
    }

    public function query(Builder $query): Builder
    {
        return parent::query($query)->where('name', '!=', 'Ghost');
    }

    public function form(Columns $mechanic): Form
    {
        return Form::make([TextInput::make($mechanic->name)->required()]);
    }

    public function table(Columns $mechanic): Table
    {
        return Table::make([TextColumn::make($mechanic->name)]);
    }
}
