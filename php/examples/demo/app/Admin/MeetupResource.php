<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\AddSpeakers;
use App\Admin\Actions\AddSpeakersToSelected;
use App\Admin\Actions\Lineup;
use App\Admin\Actions\TestStream;
use App\Admin\Items\Speaker;
use App\Admin\RelationManagers\MeetupIssues;
use App\Enums\Audience;
use App\Enums\Level;
use App\Enums\MeetupKind;
use App\Models\AgendaItem;
use App\Models\Meetup;
use App\Models\Venue;
use Halogen\Action\ActionGroup;
use Halogen\Action\ClientAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn as EntryColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Callout;
use Halogen\Form\CheckboxList;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Fieldset;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\Hidden;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\Select;
use Halogen\Form\TableColumn;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\HasNavigationBadge;
use Halogen\I18n\Timezone;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\SplitKey;
use Halogen\Schema\Status;
use Halogen\Schema\TextSize;
use Halogen\Schema\Width;
use Halogen\Table\IconColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use SortDirection;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource implements HasNavigationBadge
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

    public function navigationGroup(): string
    {
        return Desk::Events->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::CalendarDays;
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $meetups = $this->scopedQuery()->whereNull('cancelled_at')->whereBetween('starts_at', [now(), now()->addWeek()])->count();

        return $meetups === 0 ? null : new NavigationBadge((string) $meetups, tooltip: __('Meetups this week'));
    }

    public function globalSearch(Columns $meetup): GlobalSearch
    {
        return GlobalSearch::make([$meetup->title])
            ->queryUsing(fn (Builder $query): Builder => $query->with('venue'))
            ->detailsUsing(fn (Meetup $meetup): array => [
                __('Venue') => $meetup->venue->name ?? __('Online'),
                __('Date') => $meetup->starts_at->setTimezone(Timezone::current())->translatedFormat('j M Y, H:i'),
            ]);
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required()->maxLength(255)->columnSpanFull(),
            ToggleButtons::enum($meetup->kind)->default(MeetupKind::Talk)->grouped()->columnSpan(1),
            // Masterclasses are by invitation: the form shows the level and can't choose it.
            Select::make($meetup->level)
                ->options(self::levels(Level::Open))
                ->optionGroups([
                    __('Hands-on') => self::levels(Level::Beginner, Level::Intermediate),
                    __('Deep dives') => self::levels(Level::Advanced, Level::Masterclass),
                ])
                ->disabledOptions(Level::Masterclass)
                ->default(Level::Open)
                ->columnSpan(1),
            Group::make()->columns(2)->columnSpanFull()->schema([
                // Venues book their rooms by the quarter hour, and the registration closes on one too.
                DateRangePicker::make($meetup->starts_at, $meetup->ends_at)
                    ->label(__('When'))
                    ->startLabel(__('Starts at'))
                    ->endLabel(__('Ends at'))
                    ->required()
                    ->timezone(self::TIMEZONE)
                    ->minutesStep(15)
                    ->columnSpanFull(),
                DateTimePicker::make($meetup->registration_closes_at)
                    ->timezone(self::TIMEZONE)
                    ->minutesStep(15)
                    ->beforeOrEqual($meetup->starts_at)
                    ->helperText(__('Registration closes by the start.')),
            ]),
            Toggle::make($meetup->online),
            Select::relationship($meetup->venue->name)
                ->label(__('Venue'))
                ->preload()
                ->hiddenWhen(field($meetup->online)->isTrue())
                ->prohibitedIf($meetup->online, true)
                // A meetup fills its venue's room, and the organiser can still lower the capacity.
                ->afterStateUpdated(function (FormState $state) use ($meetup): void {
                    $venue = Venue::query()->find($state->get($meetup->venue_id));
                    if ($venue !== null) {
                        $state->set($meetup->capacity, $venue->capacity);
                    }
                }),
            Group::make()->visibleWhen(field($meetup->online)->isTrue())->columnSpanFull()->schema([
                Callout::make(__('Online meetups are recorded'))->description(__('Attendees agree to the recording when they join the stream.'))->status(Status::Info)->footerActions([TestStream::class]),
                TextInput::make($meetup->stream_url)
                    ->label(__('Stream URL'))
                    ->url()
                    ->startsWith('https://')
                    ->validationAttribute(__('stream address'))
                    ->nullable()
                    ->required(),
            ]),
            TextInput::make($meetup->stream_key)
                ->password()
                ->revealable()
                ->nullable()
                ->maxLength(255)
                ->visibleWhen(field($meetup->online)->isTrue()->and(field($meetup->stream_url)->filled()))
                ->columnSpanFull(),
            TextInput::make($meetup->capacity)->minValue(1)->placeholder(__('Unlimited'))->columnSpan(1),
            TextInput::make($meetup->reserved_seats)->minValue(0)->lte($meetup->capacity)->default(0)->visibleWhen(field($meetup->capacity)->filled())->columnSpan(1),
            // The organiser sees at once when the sponsors leave no seat for public registration.
            Callout::make(__('Sponsors hold every seat'))
                ->description(__('Public registration has no seats left until the capacity grows.'))
                ->status(Status::Warning)
                ->visibleWhen(field($meetup->reserved_seats)->gte(field($meetup->capacity)))
                ->columnSpanFull(),
            Select::boolean($meetup->paid)->label(__('Paid entry'))->default(false)->columnStart(1)->columnSpan(1),
            TextInput::make($meetup->price)
                ->money('VND')
                ->minValue(10_000)
                ->multipleOf(1_000)
                ->requiredWhen(field($meetup->paid)->isTrue())
                ->disabledWhen(field($meetup->paid)->isTrue()->not())
                ->prohibitedUnless($meetup->paid, true)
                ->columnSpan(1),
            Fieldset::make(__('Discovery'))->withoutBorder()->columnSpanFull()->schema([
                TagsInput::make($meetup->hashtags)
                    ->suggestions('rust', 'laravel', 'react', 'postgres', 'ai')
                    ->tagPrefix('#')
                    ->splitKeys(SplitKey::Space, SplitKey::Comma)
                    ->color(Color::Info)
                    ->maxItems(6)
                    ->tagRules('alpha_dash', 'max:30'),
                TagsInput::separated($meetup->keywords, ',')->helperText(__("The event page's meta keywords.")),
            ]),
            // The first language is the one that the meetup is held in.
            Select::make($meetup->languages)
                ->options([
                    'vi' => __('Vietnamese'),
                    'en' => __('English'),
                    'zh' => __('Chinese'),
                    'ja' => __('Japanese'),
                    'ko' => __('Korean'),
                    'fr' => __('French'),
                ])
                ->multiple()
                ->searchable()
                ->minItems(1)
                ->maxItems(3)
                ->reorderable()
                ->default('vi'),
            CheckboxList::enum($meetup->audiences)->descriptions(Audience::descriptions())->columns(2)->bulkToggleable(),
            // The website shows the blurb, so its images keep their public URLs, and it links the chapter's calendar feed.
            RichEditor::make($meetup->description)
                ->toolbarButtons([
                    [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                    [RichEditorTool::BulletList],
                    [RichEditorTool::AttachFiles],
                ])
                ->linkProtocols('webcal')
                ->fileAttachmentsDisk('public')
                ->fileAttachmentsDirectory('meetups')
                ->columnSpanFull(),
            // The event page offers each deck under the name its speaker gave it.
            FileUpload::make($meetup->slides)
                ->disk('public')
                ->directory('slides')
                ->acceptedFileTypes('application/pdf')
                ->maxSize(20_480)
                ->storeFileNamesIn($meetup->slide_names)
                ->downloadable()
                ->openable()
                ->helperText(__("The speakers' decks, after the meetup."))
                ->columnSpanFull(),
            Hidden::make($meetup->slide_names),
            $this->speakers($meetup),
            $this->agenda($meetup),
        ])->columns(2);
    }

    public function infolist(Columns $meetup): Infolist
    {
        return Infolist::make([
            TextEntry::make($meetup->title)->hiddenLabel()->size(TextSize::Lg)->weight(FontWeight::Semibold)->columnSpanFull(),
            TextEntry::make($meetup->kind)->badge()->labels(MeetupKind::options())->colors(MeetupKind::colors()),
            TextEntry::make($meetup->level)->labels(Level::options()),
            TextEntry::make($meetup->starts_at)->label(__('Starts'))->dateTime()->dateStyle(DateStyle::Long)->timezone(self::TIMEZONE),
            TextEntry::make($meetup->ends_at)->label(__('Ends'))->time()->timezone(self::TIMEZONE)->placeholder(__('Open end')),
            TextEntry::relationship($meetup->venue->name)->label(__('Venue'))->icon(Icon::MapPin)->placeholder(__('Online only')),
            IconEntry::boolean($meetup->online)->labels([true => __('Streamed'), false => __('In the room only')]),
            TextEntry::make($meetup->capacity)->numeric(0)->placeholder(__('Unlimited')),
            TextEntry::make($meetup->hashtags)->badge()->placeholder(__('No hashtags')),
            TextEntry::make($meetup->keywords)->separator(',')->badge()->color(Color::Gray)->placeholder(__('No keywords')),
            // An organiser checks each deck, by its speaker's own name for it, before the event page links to it.
            FileEntry::make($meetup->slides)->disk('public')->fileNames($meetup->slide_names)->placeholder(__('No slides'))->columnSpanFull(),
            // The guest speakers in the order that they take the stage.
            RepeatableEntry::make($meetup->speakers)
                ->placeholder(__('No guest speakers'))
                ->schema(Speaker::class, fn (Columns $speaker): array => [
                    TextEntry::make($speaker->name)->weight(FontWeight::Medium),
                    TextEntry::make($speaker->topic),
                    TextEntry::make($speaker->minutes)->suffix(' '.__('min')),
                    IconEntry::boolean($speaker->keynote)->labels([true => __('Keynote'), false => __('Talk')])->iconOnly(),
                ])
                ->table([
                    EntryColumn::make(__('Speaker')),
                    EntryColumn::make(__('Topic')),
                    EntryColumn::make(__('Slot'))->alignment(Alignment::End)->width('6rem'),
                    EntryColumn::make(__('Keynote'))->hiddenHeaderLabel()->alignment(Alignment::Center)->width('4rem'),
                ])
                ->columnSpanFull(),
        ])->columns(2);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->title)->sortable()->searchable(),
            TextColumn::make($meetup->kind)->badge()->labels(MeetupKind::options())->colors(MeetupKind::colors()),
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
            TextColumn::make($meetup->starts_at)->dateTime()->timezone(self::TIMEZONE)->sortable(),
            TextColumn::make($meetup->ends_at)->label(__('Ends'))->dateTime()->timezone(self::TIMEZONE)->toggleableHiddenByDefault(),
            TextColumn::make($meetup->price)->money('VND')->placeholder(__('Free'))->toggleableHiddenByDefault(),
            TextColumn::make($meetup->languages)->languageName()->list()->limitList(2)->toggleableHiddenByDefault(),
        ])
            ->filters([
                QueryFilter::make('upcoming')->label(__('Upcoming'))->toggle()->default()->queryUsing(fn (Builder $query) => $query->where('starts_at', '>=', now())),
            ])
            // By the city that hosts a meetup too, and by a talk on its agenda.
            ->searchable([$meetup->venue->city, $meetup->agendaItems->title])
            ->defaultSort($meetup->starts_at, SortDirection::Descending)
            ->recordActions([AddSpeakers::class, ActionGroup::make([EditAction::make(), $this->nextMonth(), DeleteAction::make()])])
            ->toolbarActions([AddSpeakersToSelected::class, DeleteBulkAction::make()]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::resource(AgendaItemResource::class)];
    }

    public function relationManagers(): array
    {
        // The edit form writes the slots itself.
        return [ResourceRelationManager::make(AgendaItemResource::class)->hiddenOn(Operation::Edit), MeetupIssues::class];
    }

    /**
     * The organisers drag the guest speakers into the order they take the stage.
     *
     * @param  Columns<Meetup>  $meetup
     * @return Repeater<Speaker>
     */
    private function speakers(Columns $meetup): Repeater
    {
        return Repeater::make($meetup->speakers, Speaker::class, fn (Columns $speaker): array => [
            TextInput::make($speaker->name)->required()->maxLength(100),
            TextInput::make($speaker->topic)->required()->maxLength(255),
            TextInput::make($speaker->minutes)->required()->minValue(5)->maxValue(120),
            TextInput::make($speaker->github)
                ->label('GitHub')
                ->validationAttribute(__('GitHub account'))
                ->nullable()
                ->rule('alpha_dash')
                ->maxLength(39)
                ->prefix('github.com/')
                ->distinct(),
            Toggle::make($speaker->keynote),
            TextInput::make($speaker->email)->email()->nullable()->requiredIfAccepted($speaker->keynote),
            FileUpload::make($speaker->headshot)->avatar()->disk('public')->directory('speakers')->maxSize(1_024),
        ])
            ->columns(2)
            ->itemLabel(fn (Columns $speaker) => $speaker->name)
            ->itemNumbers()
            ->extraItemActions(fn (Columns $speaker): array => [ClientAction::copy('Copy email', $speaker->email)->label(__('Copy email'))->icon(Icon::Mail)])
            ->addActionLabel(__('Add speaker'))
            ->maxItems(Lineup::SIZE)
            ->cloneable()
            ->collapsible()
            ->columnSpanFull();
    }

    /**
     * A slot is three short values, so the agenda reads as a running order.
     *
     * @param  Columns<Meetup>  $meetup
     * @return Repeater<AgendaItem>
     */
    private function agenda(Columns $meetup): Repeater
    {
        return Repeater::hasMany($meetup->agendaItems, fn (Columns $item): array => [
            TextInput::make($item->title)->required()->maxLength(255),
            TimePicker::make($item->starts_at)->required()->minutesStep(5),
            TextInput::make($item->minutes)->minValue(5)->maxValue(240),
        ])
            ->table([
                TableColumn::make(__('Title'))->markAsRequired(),
                TableColumn::make(__('Starts at'))->markAsRequired()->width('10rem'),
                TableColumn::make(__('Minutes'))->width('8rem'),
            ])
            ->compact()
            ->label(__('Agenda'))
            ->itemLabel(fn (Columns $item) => $item->title)
            ->addActionLabel(__('Add slot'))
            ->orderColumn(fn (Columns $item) => $item->position)
            ->maxItems(12)
            ->cloneable()
            ->columnSpanFull();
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

    /** @return array<string, string> The levels' labels, by value. */
    private static function levels(Level ...$levels): array
    {
        return array_combine(array_column($levels, 'value'), array_map(fn (Level $level): string => $level->label(), $levels));
    }
}
