<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\AddSpeakers;
use App\Admin\Actions\AddSpeakersToSelected;
use App\Admin\Actions\HandBackRoom;
use App\Admin\Actions\Lineup;
use App\Admin\Actions\PasteAgenda;
use App\Admin\Actions\TestStream;
use App\Admin\Actions\UploadSlides;
use App\Admin\Filters\Near;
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
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Barcodes\Barcode;
use Halogen\Barcodes\BarcodeFormat;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn as EntryColumn;
use Halogen\Entries\TextEntry;
use Halogen\Files\FileVisibility;
use Halogen\Form\Callout;
use Halogen\Form\CheckboxList;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\Hidden;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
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
use Halogen\Maps\Coordinates;
use Halogen\MediaLibrary\MediaCollection;
use Halogen\MediaLibrary\MediaProperty;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\IconSize;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Schema\PlannerView;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\SplitKey;
use Halogen\Schema\Status;
use Halogen\Schema\TextSize;
use Halogen\Table\Calendar;
use Halogen\Table\Count;
use Halogen\Table\FormFilter;
use Halogen\Table\IconColumn;
use Halogen\Table\Indicator;
use Halogen\Table\Planner;
use Halogen\Table\ProgressColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tags\Tags;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Lang;
use SortDirection;
use Spatie\Tags\Tag;

use function Halogen\Form\field;
use function Halogen\Form\outerField;

/** @extends \Halogen\Resource<Meetup> */
#[Navigation(icon: Icon::CalendarDays, group: Desk::Events, sort: 1)]
final class MeetupResource extends Resource implements HasNavigationBadge
{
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

    public function navigationBadge(): ?NavigationBadge
    {
        return self::weekBadge();
    }

    public static function weekBadge(): ?NavigationBadge
    {
        $meetups = Meetup::query()->whereNull('cancelled_at')->whereBetween('starts_at', [now(), now()->addWeek()])->count();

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

    public function ai(Columns $meetup): AiAccess
    {
        return AiAccess::read();
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Group::make()->schema([
                    Section::make(__('Details'))->schema([
                        TextInput::make($meetup->title)->required()->maxLength(255)->autofocus(),
                        ToggleButtons::enum($meetup->kind)->default(MeetupKind::Talk)->grouped(),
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
                            ->fileAttachmentsVisibility(FileVisibility::Public),
                    ]),
                    Section::make(__('When and where'))->columns(2)->schema([
                        // Venues book their rooms by the quarter hour, and the registration closes on one too.
                        DateRangePicker::make($meetup->starts_at, $meetup->ends_at)
                            ->label(__('When'))
                            ->hiddenLabel()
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
                            ->helperText(__('No later than the start')),
                        Toggle::make($meetup->online)->columnSpanFull(),
                        Select::relationship($meetup->venue->name)
                            ->label(__('Venue'))
                            ->nullable()
                            ->optionLabelUsing(fn (Venue $venue): string => "{$venue->name} ({$venue->city})")
                            ->preload()
                            // A moderator books a new venue from the meetup with what the night needs, or fixes one's details.
                            ->createOptionFormUsing(VenueResource::bookingForm(...))
                            ->editOptionForm()
                            ->hiddenWhen(field($meetup->online)->isTrue())
                            ->prohibitedIf($meetup->online, true)
                            // A meetup fills its venue's room, and the organiser can still lower the capacity.
                            ->afterStateUpdated(function (FormState $state) use ($meetup): void {
                                $venue = Venue::query()->find($state->get($meetup->venue_id));
                                if ($venue !== null) {
                                    $state->set($meetup->capacity, $venue->capacity);
                                }
                            })
                            ->columnSpanFull(),
                        Group::make()->visibleWhen(field($meetup->online)->isTrue())->columnSpanFull()->schema([
                            Callout::make(__('Online meetups are recorded'))->description(__('Attendees agree to the recording when they join the stream'))->status(Status::Info)->footerActions([TestStream::class]),
                            TextInput::make($meetup->stream_url)
                                ->label(__('Stream URL'))
                                ->url()
                                ->startsWith('https://')
                                ->validationAttribute(__('stream address'))
                                ->nullable()
                                ->required()
                                ->maxLength(255),
                        ]),
                        TextInput::make($meetup->stream_key)
                            ->password()
                            ->revealable()
                            ->nullable()
                            ->maxLength(255)
                            ->visibleWhen(field($meetup->online)->isTrue()->and(field($meetup->stream_url)->filled()))
                            ->columnSpanFull(),
                    ]),
                    // A running order that arrives by mail needn't be typed again.
                    Section::make(__('Programme'))->headerActions([PasteAgenda::class])->schema([
                        $this->speakers($meetup),
                        $this->agenda($meetup),
                    ]),
                    Section::make(__('Files'))->schema([
                        // The event page offers each deck under the name its speaker gave it.
                        FileUpload::make($meetup->slides)
                            ->disk('public')
                            ->directory('slides')
                            ->acceptedFileTypes('application/pdf')
                            ->maxSize(20_480)
                            ->storeFileNamesIn($meetup->slide_names)
                            ->downloadable()
                            ->openable()
                            ->columnSpanFull(),
                        Hidden::make($meetup->slide_names),
                        self::photos()->maxFiles(12)->reorderable()->imageEditor()->existingMedia()->input($meetup->input('photos'))->label(__('Photos'))->columnSpanFull(),
                    ]),
                    // The caretaker signs on the meetup's page. Here an editor clears a signature given by mistake.
                    Section::make(__('Room return'))
                        ->description(__("The venue's caretaker signs once the evening is over"))
                        ->hiddenOn(Operation::Create)
                        ->visibleWhen(field($meetup->online)->isTrue()->not())
                        ->schema([RoomReturn::signature()->field($meetup->input('room_return'))]),
                ]),
                Group::make()->withoutGrow()->schema([
                    Section::make(__('Seats and price'))->columns(['default' => 2])->schema([
                        TextInput::make($meetup->capacity)->minValue(1)->placeholder(__('Unlimited'))->columnSpanFull(),
                        TextInput::make($meetup->reserved_seats)->minValue(0)->lte($meetup->capacity)->default(0)->visibleWhen(field($meetup->capacity)->filled())->columnSpanFull(),
                        // The organiser sees at once when the sponsors leave no seat for public registration.
                        Callout::make(__('Sponsors hold every seat'))
                            ->description(__('Public registration has no seats left until the capacity grows'))
                            ->status(Status::Warning)
                            ->visibleWhen(field($meetup->reserved_seats)->gte(field($meetup->capacity)))
                            ->columnSpanFull(),
                        Select::boolean($meetup->paid)->label(__('Paid entry'))->default(false),
                        TextInput::make($meetup->price)
                            ->money('VND')
                            ->minValue(10_000)
                            ->multipleOf(1_000)
                            ->requiredWhen(field($meetup->paid)->isTrue())
                            ->disabledWhen(field($meetup->paid)->isTrue()->not())
                            ->prohibitedUnless($meetup->paid, true),
                    ]),
                    Section::make(__('Audience'))->schema([
                        // Masterclasses are by invitation: the form shows the level and can't choose it.
                        Select::make($meetup->level)
                            ->options(self::levels(Level::Open))
                            ->optionGroups([
                                __('Hands-on') => self::levels(Level::Beginner, Level::Intermediate),
                                __('Deep dives') => self::levels(Level::Advanced, Level::Masterclass),
                            ])
                            ->disabledOptions(Level::Masterclass)
                            ->default(Level::Open),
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
                        CheckboxList::enum($meetup->audiences)->descriptions(Audience::descriptions())->bulkToggleable(),
                    ]),
                    Section::make(__('Discovery'))->schema([
                        self::topics()->input($meetup->input('topics'))->newTagsFor('create', Tag::class)->emptyMessage(__('No topics match.')),
                        TagsInput::make($meetup->hashtags)
                            ->suggestions('rust', 'laravel', 'react', 'postgres', 'ai')
                            ->tagPrefix('#')
                            ->splitKeys(SplitKey::Space, SplitKey::Comma)
                            ->color(Color::Info)
                            ->maxItems(6)
                            ->tagRules(['alpha_dash', 'max:30']),
                        TagsInput::separated($meetup->keywords, ','),
                    ]),
                ]),
            ]),
        ])->tableOfContents();
    }

    public function infolist(Columns $meetup): Infolist
    {
        return Infolist::make([
            TextEntry::make($meetup->title)->hiddenLabel()->size(TextSize::Lg)->weight(FontWeight::Semibold)->columnSpanFull(),
            TextEntry::enum($meetup->kind)->badge()->withoutIcons(),
            TextEntry::enum($meetup->level),
            TextEntry::make($meetup->starts_at)->label(__('Starts'))->dateTime()->dateStyle(DateStyle::Long)->timezone(self::TIMEZONE),
            TextEntry::make($meetup->ends_at)->label(__('Ends'))->time()->timezone(self::TIMEZONE)->placeholder(__('Open end')),
            TextEntry::relationship($meetup->venue->name)->label(__('Venue'))->icon(Icon::MapPin)->placeholder(__('Online only'))
                ->peekUsing(Venue::class, fn (Columns $venue): array => [$venue->address, $venue->city, $venue->capacity, $venue->phone]),
            IconEntry::boolean($meetup->online)->labels([true => __('Streamed'), false => __('In the room only')]),
            TextEntry::make($meetup->capacity)->numeric(0)->placeholder(__('Unlimited')),
            // The desk prints this page for the room's door, where a guest's phone opens the stream.
            Barcode::computed(fn (Meetup $meetup): ?string => $meetup->stream_url)
                ->format(BarcodeFormat::QrCode)
                ->label(__('Watch the stream'))
                ->withoutText()
                ->entry('stream_code')
                ->visibleUsing(fn (Meetup $meetup): bool => $meetup->online && $meetup->stream_url !== null),
            ProgressEntry::make($meetup->reserved_seats)->max($meetup->capacity)->thresholds([50 => Color::Warning, 100 => Color::Danger]),
            self::topics()->entry('topic_names')->label(__('Topics'))->placeholder(__('No topics')),
            TextEntry::make($meetup->hashtags)->badge()->placeholder(__('No hashtags')),
            TextEntry::make($meetup->keywords)->separator(',')->badge()->color(Color::Gray)->placeholder(__('No keywords')),
            self::photos()->entry('photos')->label(__('Photos'))->square()->wrap()->columnSpanFull(),
            // Who took the room back, should the venue ask later what state it was in.
            RoomReturn::signature()->entry()->visibleUsing(fn (Meetup $meetup): bool => $meetup->hasUsedItsRoom())->columnSpanFull(),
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
            self::photos()->column('photos')->label(__('Photos'))->imageSize(32)->limit(3)->toggleable(),
            TextColumn::make($meetup->title)->sortable()->searchable()->cardTitle(),
            TextColumn::enum($meetup->kind)->badge()->withoutIcons()->cardBadge(),
            TextColumn::relationship($meetup->venue->name)->label(__('Venue'))->icon(Icon::MapPin)->sortable()->searchable()->cardMeta(),
            IconColumn::boolean($meetup->online)
                ->label(__('Where'))
                ->trueIcon(Icon::Video)
                ->falseIcon(Icon::MapPin)
                ->trueColor(Color::Info)
                ->falseColor(Color::Gray)
                ->labels([true => __('Streamed'), false => __('In the room only')])
                ->iconOnly()
                // An organiser checks the stream from the list, beside the open page.
                ->urlUsing(fn (Meetup $meetup): ?string => $meetup->online ? $meetup->stream_url : null)
                ->openUrlInNewTab()
                ->summarize(Count::make()->icons())
                ->toggleableHiddenByDefault(),
            TextColumn::make($meetup->starts_at)
                ->dateTime()
                ->sortable()
                ->colorUsing(fn (Meetup $meetup): ?Color => $meetup->cancelled_at === null ? null : Color::Danger)
                ->iconUsing(fn (Meetup $meetup): ?Icon => $meetup->cancelled_at === null ? null : Icon::CalendarX)
                ->tooltipUsing(fn (Meetup $meetup): ?string => $meetup->cancellation_reason)
                ->cardMeta(),
            TextColumn::make($meetup->ends_at)->label(__('Ends'))->time()->toggleableHiddenByDefault(),
            ProgressColumn::make($meetup->reserved_seats)
                ->max($meetup->capacity)
                ->thresholds([50 => Color::Warning, 100 => Color::Danger])
                ->descriptionUsing(fn (Meetup $meetup): ?string => $meetup->capacity === null ? Lang::string('Unlimited') : null)
                ->cardMeta(),
            TextColumn::make($meetup->price)->money('VND')->placeholder(__('Free'))->toggleableHiddenByDefault(),
            TextColumn::make($meetup->languages)->languageName()->list()->limitList(2)->toggleableHiddenByDefault(),
            IconColumn::exists($meetup->agendaItems)->label(__('Agenda')),
            IconColumn::enum($meetup->audiences)
                ->icons([
                    Audience::Beginners->value => Icon::Sprout,
                    Audience::Experts->value => Icon::Award,
                    Audience::Students->value => Icon::GraduationCap,
                    Audience::Teams->value => Icon::Users,
                ])
                ->size(IconSize::Sm)
                ->toggleableHiddenByDefault(),
            self::topics()->column('topic_names')->label(__('Topics'))->toggleableHiddenByDefault(),
            TextColumn::make($meetup->hashtags)->bulleted()->limitList(2)->expandableLimitedList()->toggleableHiddenByDefault(),
            TextColumn::make($meetup->keywords)->separator(',')->badge()->toggleableHiddenByDefault(),
        ])
            ->filters([
                QueryFilter::make('upcoming')->label(__('Upcoming'))->toggle()->default()->queryUsing(fn (Builder $query) => $query->where('starts_at', '>=', now())),
                self::topics()->filter('topics')->label(__('Topics')),
                // Two nights in one city share its readers, so an organiser looks around a place before booking it.
                FormFilter::make('near', Near::class, fn (Columns $near): array => [
                    Coordinates::make($near->latitude, $near->longitude)->center(21.0285, 105.8542)->zoom(10)->required()->picker(),
                    TextInput::make($near->km)
                        ->label(__('Within'))
                        ->required()
                        ->integer()
                        ->minValue(1)
                        ->maxValue(1000)
                        ->suffix('km')
                        ->helperText(__('Measured from the pin')),
                ])
                    ->label(__('Near a place'))
                    ->queryUsing(self::near(...))
                    ->indicatorsUsing(fn (Near $near): array => [
                        Indicator::make(__('Within :km km of :lat, :lng', ['km' => $near->km, 'lat' => $near->latitude, 'lng' => $near->longitude]))->removable(),
                    ]),
            ])
            // Organisers spread the nights over the month, and drag one to the day that the venue has free. A workshop and a
            // social, as their titles say, stand out from the talks.
            ->calendar(Calendar::make($meetup->starts_at)->end($meetup->ends_at)->title($meetup->title)->color(new CustomColor('chlorine'))->colorUsing(self::kindColor(...)))
            // Before they book a venue, they look at which nights of the month it is taken.
            ->planner(Planner::make($meetup->starts_at)->end($meetup->ends_at)->relationship($meetup->venue->name)->nullable()->title($meetup->title)->color(new CustomColor('chlorine'))->colorUsing(self::kindColor(...))->defaultView(PlannerView::Month))
            // By the city that hosts a meetup too, and by a talk on its agenda.
            ->searchable([$meetup->venue->city, $meetup->agendaItems->title])
            ->defaultSortBy([Sort::using('next_occurrence', self::byNextOccurrence(...))])
            ->recordActions([AddSpeakers::class, UploadSlides::class, ActionGroup::make([EditAction::make(), $this->nextMonth($meetup), DeleteAction::make()])])
            ->toolbarActions([AddSpeakersToSelected::class, DeleteBulkAction::make()]);
    }

    /**
     * The meetups still to come, the soonest first, then the cancelled ones, then those past.
     *
     * @param  Builder<Meetup>  $query
     */
    private static function byNextOccurrence(Builder $query, SortDirection $direction): void
    {
        $isDescending = $direction === SortDirection::Descending;
        $query->orderByRaw($isDescending ? 'starts_at < ? desc' : 'starts_at < ?', [now()])
            ->orderByRaw($isDescending ? 'cancelled_at is not null desc' : 'cancelled_at is not null')
            ->orderBy('starts_at', $direction);
    }

    // The talks keep the color of the calendar and the planner.
    private static function kindColor(Meetup $meetup): ?Color
    {
        return match ($meetup->kind) {
            MeetupKind::Talk => null,
            MeetupKind::Workshop => Color::Warning,
            MeetupKind::Social => Color::Success,
        };
    }

    /**
     * The meetups whose venue is in the square that reaches so far to each side of the place.
     *
     * @param  Builder<Meetup>  $query
     */
    private static function near(Builder $query, Near $near): void
    {
        // A degree of latitude is 111.32 km, and one of longitude narrows toward the poles.
        $north = $near->km / 111.32;
        $east = $north / max(cos(deg2rad($near->latitude)), 0.01);
        $venues = Venue::query()->whereNotNull('latitude')->whereNotNull('longitude')->get()->filter(fn (Venue $venue): bool => abs((float) $venue->latitude - $near->latitude) <= $north
            && abs((float) $venue->longitude - $near->longitude) <= $east);
        $query->whereIn('venue_id', $venues->modelKeys());
    }

    public function viewHeaderActions(Columns $meetup): array
    {
        return [HandBackRoom::class];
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
                ->alphaDash()
                ->maxLength(39)
                ->prefix('github.com/')
                ->distinct(),
            // A social evening has guests and no keynote.
            Toggle::make($speaker->keynote)->hiddenWhen(outerField($meetup->kind)->eq(MeetupKind::Social)),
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
            ->columnSpanFull()
            ->afterStateUpdated(function (FormState $state) use ($meetup): void {
                $this->moveOverlapping($meetup, $state);
                $this->extendEnd($meetup, $state);
            });
    }

    /**
     * A slot that starts before the one above it ends moves to that end, up to midnight. A break that the organiser left stays.
     *
     * @param  Columns<Meetup>  $meetup
     */
    private function moveOverlapping(Columns $meetup, FormState $state): void
    {
        $end = 0;
        $state->eachItem($meetup->agendaItems, function (FormState $slot, Columns $item) use (&$end): void {
            $time = $slot->get($item->starts_at);
            if ($time === null) {
                return;
            }
            [$hour, $minute] = array_map(intval(...), explode(':', $time));
            $start = $hour * 60 + $minute;
            if ($start < $end && $end < 24 * 60) {
                $start = $end;
                $slot->set($item->starts_at, sprintf('%02d:%02d:00', intdiv($start, 60), $start % 60));
            }
            $end = $start + ($slot->get($item->minutes) ?? 0);
        });
    }

    /**
     * An agenda that runs past the meetup's end moves it, to the quarter hour that the venue is booked by.
     *
     * @param  Columns<Meetup>  $meetup
     */
    private function extendEnd(Columns $meetup, FormState $state): void
    {
        $day = $state->get($meetup->starts_at)?->setTimezone(self::TIMEZONE);
        $last = $day === null ? null : $state->items($meetup->agendaItems)
            ->whereNotNull('starts_at')
            ->map(fn (AgendaItem $slot) => $day->copy()->setTimeFromTimeString($slot->starts_at)->addMinutes($slot->minutes ?? 0)->ceilMinutes(15))
            ->max();
        if ($last !== null && $last->greaterThan($state->get($meetup->ends_at) ?? $day->copy()->startOfDay())) {
            $state->set($meetup->ends_at, $last->utc());
        }
    }

    /** @param Columns<Meetup> $meetup */
    private function nextMonth(Columns $meetup): ReplicateAction
    {
        return ReplicateAction::make()
            ->label(__("Duplicate as next month's meetup"))
            ->modalDescription(__("Slides and photos aren't copied"))
            ->copiedItems([$meetup->agendaItems])
            ->excludedAttributes([$meetup->input('photos')])
            ->mutateRecordDataUsing(fn (array $values, Meetup $last): array => [
                ...$values,
                'starts_at' => $last->starts_at->addMonthNoOverflow(),
                'ends_at' => $last->ends_at?->addMonthNoOverflow(),
                'registration_closes_at' => $last->registration_closes_at?->addMonthNoOverflow(),
            ]);
    }

    private static function topics(): Tags
    {
        return Tags::ofType('topic');
    }

    private static function photos(): MediaCollection
    {
        return MediaCollection::make('photos')->preview('thumb')->properties(self::photoTexts());
    }

    /**
     * What the event page says with each photo. A photo often comes up on the night, so neither holds its save, and the
     * editors describe the rest on the Photos page.
     *
     * @return list<MediaProperty>
     */
    public static function photoTexts(): array
    {
        return [MediaProperty::alternativeText(), MediaProperty::credit()];
    }

    /** @return array<string, string> The levels' labels, by value. */
    private static function levels(Level ...$levels): array
    {
        return array_combine(array_column($levels, 'value'), array_map(fn (Level $level): string => $level->label(), $levels));
    }
}
