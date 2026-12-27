<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\LocateOnMap;
use App\Admin\Actions\ScheduleMeetup;
use App\Admin\RelationManagers\VenueMeetups;
use App\Admin\Widgets\VenueActivity;
use App\Enums\Amenity;
use App\Models\Meetup;
use App\Models\Venue;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Action\UrlAction;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\KeyValueEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TextEntry;
use Halogen\Files\FileVisibility;
use Halogen\Form\Actions;
use Halogen\Form\Fieldset;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FusedGroup;
use Halogen\Form\KeyValue;
use Halogen\Form\PhoneInput;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Maps\Coordinates;
use Halogen\Resource;
use Halogen\Schema\Alignment;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Schema\PanelLayout;
use Halogen\Table\ImageColumn;
use Halogen\Table\Panel;
use Halogen\Table\Split;
use Halogen\Table\Stack;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Venue> */
#[Navigation(icon: Icon::MapPin, group: Desk::Events, sort: 2)]
final class VenueResource extends Resource
{
    // Where the magazine runs its meetups.
    private const array COUNTRIES = ['VN', 'SG', 'TH'];

    public function recordTitle(Columns $venue): Column
    {
        return $venue->name;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function globalSearch(Columns $venue): GlobalSearch
    {
        return GlobalSearch::make([$venue->name, $venue->city]);
    }

    public function ai(Columns $venue): AiAccess
    {
        return AiAccess::read();
    }

    public function form(Columns $venue): Form
    {
        return Form::make([
            TextInput::make($venue->name)->required()->maxLength(255),
            TextInput::make($venue->capacity)->required()->minValue(1)->suffix(__('seats')),
            Fieldset::make(__('Address'))->withoutBorder()->columnSpanFull()->schema([
                TextInput::make($venue->address)->label(__('Street'))->required()->maxLength(255)->columnSpanFull(),
                FusedGroup::make(__('Postal code and city'))->columns(3)->schema([
                    TextInput::make($venue->postal_code)->integer()->minLength(5)->maxLength(6)->nullable()->autocomplete(Autocomplete::PostalCode),
                    TextInput::make($venue->city)
                        ->required()
                        ->maxLength(100)
                        ->datalist('Hà Nội', 'Hồ Chí Minh City', 'Đà Nẵng', 'Singapore', 'Bangkok')
                        ->autocapitalize(Autocapitalize::Words)
                        ->autocomplete(Autocomplete::AddressLevel2)
                        ->columnSpan(2),
                ]),
                Select::country($venue->country_code)->label(__('Country'))->only(...self::COUNTRIES)->required(),
                Actions::make([LocateOnMap::class]),
            ]),
            PhoneInput::make($venue->phone)->defaultCountry('VN')->only(...self::COUNTRIES)->nullable()->autocomplete(Autocomplete::Off),
            TextInput::make($venue->website)->url()->nullable()->prefixIcon(Icon::Globe)->maxLength(255),
            ToggleButtons::enum($venue->amenities)->multiple()->tooltips(Amenity::options())->hiddenButtonLabels()->columnSpanFull(),
            KeyValue::make($venue->details)
                ->visibleFor('viewDetails')
                ->keyLabel(__('Detail'))
                ->valueLabel(__('Value'))
                ->keyPlaceholder(__('Door code'))
                ->valuePlaceholder('2468#')
                ->helperText(__('For example, door code, Wi-Fi, contact'))
                ->reorderable()
                ->columnSpanFull(),
            // The first photo leads on the website, whose gallery shows ten at most.
            FileUpload::make($venue->photos)
                ->image()
                ->disk('public')
                ->directory('venues')
                ->reorderable()
                ->maxFiles(10)
                ->panelLayout(PanelLayout::Grid)
                ->appendFiles()
                ->columnSpanFull(),
            // Hanoi, where most of the venues are, until the organiser drops a pin.
            self::place($venue)->picker()->columnSpanFull(),
        ])->columns(2);
    }

    /**
     * What a meetup asks of a venue that it books.
     *
     * @param  Columns<Venue>  $venue
     */
    public static function bookingForm(Columns $venue): Form
    {
        return Form::make([
            TextInput::make($venue->name)->required()->maxLength(255),
            TextInput::make($venue->capacity)->required()->minValue(1)->suffix(__('seats')),
            TextInput::make($venue->address)->required()->maxLength(255)->columnSpanFull(),
            TextInput::make($venue->city)->required()->maxLength(100),
            Select::country($venue->country_code)->label(__('Country'))->only(...self::COUNTRIES)->required(),
        ])->columns(2);
    }

    public function infolist(Columns $venue): Infolist
    {
        return Infolist::make([
            TextEntry::make($venue->address)->inlineLabel()->icon(Icon::MapPin),
            TextEntry::make($venue->capacity)->inlineLabel()->numeric(0)->suffix(' '.__('seats'))->alignment(Alignment::End),
            TextEntry::make($venue->city),
            TextEntry::make($venue->country_code)->label(__('Country'))->countryName(),
            // Organisers call the venue from their phones on the night, or paste its number into a message.
            TextEntry::make($venue->phone)->phone()->copyable()->placeholder(__('No phone')),
            ImageEntry::make($venue->photos)
                ->alt(__('Photo of the venue'))
                ->disk('public')
                ->openable()
                ->stacked()
                ->limit(4)
                ->size(96)
                ->placeholder(__('No photos'))
                ->columnSpanFull(),
            TextEntry::count($venue->meetups)->label(__('Meetups booked'))->numeric(0),
            // The months when it is busy, which an organiser plans around.
            SparklineEntry::trend($venue->meetups->starts_at)->per(Interval::Month)->last(12)->label(__('Meetups per month')),
            KeyValueEntry::make($venue->details)->visibleFor('viewDetails')->keyLabel(__('Detail'))->valueLabel(__('Value'))->columnSpanFull(),
            self::place($venue)->entry('place')->columnSpanFull(),
            RepeatableEntry::relationship($venue->meetups)
                ->label(__('Meetups'))
                ->placeholder(__('No meetups yet'))
                ->grid(2)
                ->schema(Meetup::class, fn (Columns $meetup): array => [
                    TextEntry::make($meetup->title)->hiddenLabel(),
                    TextEntry::make($meetup->starts_at)->label(__('Starts'))->dateTime(),
                    TextEntry::make($meetup->ends_at)->label(__('Ends'))->time()->placeholder(__('Open end')),
                    TextEntry::make($meetup->price)->label(__('Entry'))->money('VND')->placeholder(__('Free')),
                ])
                ->columnSpanFull(),
        ])->columns(2);
    }

    public function table(Columns $venue): Table
    {
        return Table::make([
            // An organiser looks around the rooms of several venues without leaving the list.
            ImageColumn::make($venue->photos)
                ->alt(__('Photo of the venue'))
                ->openable()
                ->disk('public')
                ->visibility(FileVisibility::Public)
                ->stacked()
                ->limit(3),
            Split::make([
                Stack::make([
                    TextColumn::make($venue->name)->weight(FontWeight::Semibold)->sortable()->searchable(),
                    TextColumn::make($venue->city)->sortable()->searchable(),
                ]),
                // An organiser who searches a city reads how many seats its venues hold together.
                TextColumn::make($venue->capacity)->numeric(0)->suffix(' '.__('seats'))->sortable()->summarize(Sum::make()),
            ])->from(ContainerSize::Xs),
            Panel::make([self::place($venue)->column('place')])->collapsed(),
        ])->contentGrid(['default' => 1, '3xl' => 2, '5xl' => 3])->clientSide();
    }

    /** @param Columns<Venue> $venue */
    private static function place(Columns $venue): Coordinates
    {
        return Coordinates::make($venue->latitude, $venue->longitude)->center(21.0285, 105.8542);
    }

    /** An organiser books the next night at a venue once nothing else is on around it. */
    public function viewHeaderActions(Columns $venue): array
    {
        return [
            ScheduleMeetup::class,
            UrlAction::make('Meetups nearby')
                ->label(__('Meetups nearby'))
                ->icon(Icon::Radar)
                ->urlUsing(fn (Venue $venue): ?string => $venue->latitude === null || $venue->longitude === null ? null : MeetupResource::indexUrl(['filter' => ['near' => ['km' => 50, 'latitude' => $venue->latitude, 'longitude' => $venue->longitude]]])),
            EditAction::make(),
        ];
    }

    public function footerWidgets(): array
    {
        return [VenueActivity::make()->on(Page::View)];
    }

    public function relationManagers(): array
    {
        return [VenueMeetups::class];
    }
}
