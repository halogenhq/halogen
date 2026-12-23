<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Slot> */
final class SlotResource extends Resource
{
    protected string $model = Slot::class;

    public function recordTitle(Columns $slot): Column
    {
        return $slot->title;
    }

    public function form(Columns $slot): Form
    {
        return Form::make([TextInput::make($slot->title)->required()]);
    }

    public function table(Columns $slot): Table
    {
        return Table::make([TextColumn::make($slot->title)]);
    }

    public function query(Builder $query): Builder
    {
        return $query->where('secret', false);
    }
}
