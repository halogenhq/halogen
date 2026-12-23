<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Venue> */
class VenueResource extends Resource
{
    protected string $model = Venue::class;

    public function tenantOwnershipRelationship(Columns $venue): Relation
    {
        return $venue->publications;
    }

    public function recordTitle(Columns $venue): Column
    {
        return $venue->name;
    }

    public function form(Columns $venue): Form
    {
        return Form::make([
            TextInput::make($venue->name)->required()->unique()->maxLength(120),
        ]);
    }

    public function table(Columns $venue): Table
    {
        return Table::make([TextColumn::make($venue->name)]);
    }
}
