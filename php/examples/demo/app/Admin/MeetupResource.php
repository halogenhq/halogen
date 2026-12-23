<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\MeetupKind;
use App\Models\Meetup;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use SortDirection;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    // The meetups are in Hanoi, wherever the organiser is.
    private const string TIMEZONE = 'Asia/Ho_Chi_Minh';

    public function recordTitle(Columns $meetup): Column
    {
        return $meetup->title;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required()->maxLength(255)->columnSpanFull(),
            DateTimePicker::make($meetup->starts_at)->timezone(self::TIMEZONE)->withoutSeconds()->required(),
            DateTimePicker::make($meetup->ends_at)->timezone(self::TIMEZONE)->withoutSeconds(),
            DateTimePicker::make($meetup->registration_closes_at)
                ->timezone(self::TIMEZONE)
                ->withoutSeconds()
                ->helperText(__('Registration closes by the start.')),
            Toggle::make($meetup->online),
            Select::relationship($meetup->venue->name)->label(__('Venue'))->preload()->hiddenWhen(field($meetup->online)->isTrue()),
            TextInput::make($meetup->stream_url)
                ->label(__('Stream URL'))
                ->url()
                ->nullable()
                ->required()
                ->visibleWhen(field($meetup->online)->isTrue()),
            TextInput::make($meetup->stream_key)
                ->password()
                ->revealable()
                ->nullable()
                ->maxLength(255)
                ->visibleWhen(field($meetup->online)->isTrue()),
            TextInput::make($meetup->capacity)->minValue(1)->placeholder(__('Unlimited')),
            TextInput::make($meetup->reserved_seats)->minValue(0)->default(0)->visibleWhen(field($meetup->capacity)->filled()),
        ]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->title)->sortable()->searchable(),
            TextColumn::make($meetup->kind)->badge()->labels(MeetupKind::options())->color(Color::Info)->colors([
                MeetupKind::Workshop->value => Color::Warning,
                MeetupKind::Social->value => Color::Success,
            ]),
            TextColumn::relationship($meetup->venue->name)->label(__('Venue'))->icon(Icon::MapPin)->sortable()->searchable(),
            IconColumn::boolean($meetup->online)
                ->label(__('Where'))
                ->trueIcon(Icon::Video)
                ->falseIcon(Icon::MapPin)
                ->trueColor(Color::Info)
                ->falseColor(Color::Gray)
                ->labels([true => __('Streamed'), false => __('In the room only')])
                ->iconOnly()
                ->toggleableHiddenByDefault(),
            TextColumn::make($meetup->starts_at)->dateTime()->sortable(),
            TextColumn::make($meetup->ends_at)->label(__('Ends'))->dateTime()->toggleableHiddenByDefault(),
            TextColumn::make($meetup->price)->money('VND')->placeholder(__('Free'))->toggleableHiddenByDefault(),
        ])
            ->filters([
                QueryFilter::make('upcoming')->label(__('Upcoming'))->toggle()->default()->queryUsing(fn (Builder $query) => $query->where('starts_at', '>=', now())),
            ])
            // By the city that hosts a meetup too, and by a talk on its agenda.
            ->searchable([$meetup->venue->city, $meetup->agendaItems->title])
            ->defaultSort($meetup->starts_at, SortDirection::Descending)
            ->recordActions([ActionGroup::make([EditAction::make(), $this->nextMonth(), DeleteAction::make()])]);
    }

    private function nextMonth(): ReplicateAction
    {
        return ReplicateAction::make()
            ->label(__("Duplicate as next month's meetup"))
            ->modalDescription(__("The copy starts a month later, without this meetup's slides, photos and agenda."))
            ->mutateRecordDataUsing(fn (array $values, Meetup $meetup): array => [
                ...$values,
                'starts_at' => $meetup->starts_at->addMonthNoOverflow(),
                'ends_at' => $meetup->ends_at?->addMonthNoOverflow(),
                'registration_closes_at' => $meetup->registration_closes_at?->addMonthNoOverflow(),
            ]);
    }
}
