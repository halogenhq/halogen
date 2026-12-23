<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Venue;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Venue> */
final class VenueResource extends Resource
{
    protected string $model = Venue::class;

    public function recordTitle(Columns $venue): Column
    {
        return $venue->name;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $venue): Form
    {
        return Form::make([
            TextInput::make($venue->name)->required()->maxLength(255),
            TextInput::make($venue->capacity)->required()->minValue(1)->suffix(__('seats')),
            TextInput::make($venue->address)->label(__('Street'))->required()->maxLength(255)->columnSpanFull(),
            TextInput::make($venue->postal_code)->nullable()->maxLength(6),
            TextInput::make($venue->city)->required()->maxLength(100),
            TextInput::make($venue->country_code)->label(__('Country'))->required()->maxLength(2),
            TextInput::make($venue->phone)->tel()->nullable(),
            TextInput::make($venue->website)->url()->nullable()->prefixIcon(Icon::Globe)->maxLength(255),
        ]);
    }

    public function table(Columns $venue): Table
    {
        return Table::make([
            TextColumn::make($venue->name)->sortable()->searchable(),
            TextColumn::make($venue->city)->sortable()->searchable(),
            TextColumn::make($venue->capacity)->numeric(0)->suffix(' '.__('seats'))->sortable(),
        ]);
    }
}
