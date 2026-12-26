<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Admin\Actions\CancelMeetup;
use App\Enums\MeetupKind;
use App\Models\Meetup;
use App\Models\Venue;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\IconColumn;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends RelationManager<Venue, Meetup> */
final class VenueMeetups extends RelationManager
{
    public function relationship(Columns $venue): Relation
    {
        return $venue->meetups;
    }

    public function title(): string
    {
        return __('Meetups');
    }

    public function icon(): Icon
    {
        return Icon::CalendarDays;
    }

    public function recordTitle(Columns $meetup): Column
    {
        return $meetup->title;
    }

    /** The meetups held there are what a venue's page is about. */
    public function isEager(): bool
    {
        return true;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required()->maxLength(255),
            Select::enum($meetup->kind)->required(),
            DateTimePicker::make($meetup->starts_at)->required()->timezone('Asia/Ho_Chi_Minh'),
            // After an evening there, its decks join it from the venue's page.
            FileUpload::make($meetup->slides)
                ->disk('public')
                ->directory('slides')
                ->acceptedFileTypes('application/pdf')
                ->maxSize(20_480)
                ->storeFileNamesIn($meetup->slide_names)
                ->downloadable()
                ->openable()
                ->hiddenOn(Operation::Create),
            Hidden::make($meetup->slide_names)->hiddenOn(Operation::Create),
        ]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            IconColumn::make($meetup->kind)->icons(MeetupKind::icons())->colors(MeetupKind::colors()),
            TextColumn::make($meetup->title)->searchable(),
            TextColumn::make($meetup->starts_at)->dateTime()->sortable(),
            ProgressColumn::make($meetup->reserved_seats)->label(__('Reserved'))->max($meetup->capacity)->thresholds([50 => Color::Warning, 100 => Color::Danger]),
        ])
            ->defaultSort($meetup->starts_at, SortDirection::Descending)
            ->recordActions([EditAction::make(), CancelMeetup::class, DeleteAction::make()])->toolbarActions([]);
    }
}
