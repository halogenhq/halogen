<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\UntranslatedFilter;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->translatable()->required(),
            TextInput::make($meetup->notes)->translatable(),
            TextInput::make($meetup->city)->required(),
        ]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->title)->translatable()->searchable()->sortable(),
            TextColumn::make($meetup->notes)->translatable(),
        ])->filters([UntranslatedFilter::make($meetup->title)]);
    }

    public function infolist(Columns $meetup): Infolist
    {
        return Infolist::make([TextEntry::make($meetup->title)->translatable()]);
    }
}
