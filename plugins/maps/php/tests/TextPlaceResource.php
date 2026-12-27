<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Maps\Coordinates;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Venue> */
final class TextPlaceResource extends Resource
{
    protected string $model = Venue::class;

    public function form(Columns $venue): Form
    {
        return Form::make([Coordinates::make($venue->name, $venue->longitude)->picker()]);
    }

    public function table(Columns $venue): Table
    {
        return Table::make([TextColumn::make($venue->name)]);
    }
}
