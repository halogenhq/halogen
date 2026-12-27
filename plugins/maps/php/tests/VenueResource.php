<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Maps\Coordinates;
use Halogen\Resource;
use Halogen\Table\FormFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Venue> */
final class VenueResource extends Resource
{
    protected string $model = Venue::class;

    /** @param Columns<Venue> $venue */
    private static function place(Columns $venue): Coordinates
    {
        return Coordinates::make($venue->latitude, $venue->longitude)->center(21.0285, 105.8542)->zoom(12);
    }

    public function form(Columns $venue): Form
    {
        return Form::make([
            TextInput::make($venue->name)->required(),
            self::place($venue)->picker(),
            Coordinates::make($venue->gate_latitude, $venue->gate_longitude)->label('Gate')->editableFor('moveGate')->picker(),
        ]);
    }

    public function infolist(Columns $venue): Infolist
    {
        return Infolist::make([self::place($venue)->entry('place')]);
    }

    public function table(Columns $venue): Table
    {
        return Table::make([TextColumn::make($venue->name), self::place($venue)->column('place')])->filters([
            FormFilter::make('near', Near::class, fn (Columns $near): array => [Coordinates::make($near->latitude, $near->longitude)->required()->picker()])
                ->queryUsing(fn (Builder $venues, Near $near): Builder => $venues->whereBetween('latitude', [$near->latitude - 1, $near->latitude + 1])->whereBetween('longitude', [$near->longitude - 1, $near->longitude + 1])),
        ]);
    }
}
