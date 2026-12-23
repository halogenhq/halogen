<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\AgendaItem;
use App\Models\Meetup;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Meetup, AgendaItem> */
final class MeetupAgenda extends RelationManager
{
    public function relationship(Columns $meetup): Relation
    {
        return $meetup->agendaItems;
    }

    public function title(): string
    {
        return __('Agenda');
    }

    public function icon(): Icon
    {
        return Icon::ListOrdered;
    }

    /** The edit form writes the slots itself. */
    public function hiddenOn(): array
    {
        return [Operation::Edit];
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            TextInput::make($item->title)->required()->maxLength(255)->columnSpanFull(),
            TimePicker::make($item->starts_at)->required()->minutesStep(5),
            TextInput::make($item->minutes)->minValue(5)->maxValue(240),
            Toggle::make($item->confirmed)->helperText(__('Agreed with its speaker: it can move, but not go.')),
        ])->columns(2);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::make($item->starts_at),
            TextColumn::make($item->title)->searchable(),
            TextColumn::make($item->minutes),
            IconColumn::boolean($item->confirmed),
        ])->defaultSort($item->position)->recordActions([ViewAction::make()])->toolbarActions([]);
    }
}
