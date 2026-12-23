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

/** @extends \Halogen\Resource<Band> */
final class BandResource extends Resource
{
    protected string $model = Band::class;

    public function recordTitle(Columns $band): Column
    {
        return $band->name;
    }

    public function form(Columns $band): Form
    {
        return Form::make([TextInput::make($band->name)->required()]);
    }

    public function table(Columns $band): Table
    {
        return Table::make([TextColumn::make($band->name)]);
    }

    public function relationManagers(): array
    {
        return [BandFestivals::class];
    }

    public function query(Builder $query): Builder
    {
        return $query->where('secret', false);
    }
}
