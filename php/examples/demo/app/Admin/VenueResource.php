<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\RelationManagers\VenueMeetups;
use App\Enums\Amenity;
use App\Models\Venue;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Files\FileVisibility;
use Halogen\Form\Fieldset;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FusedGroup;
use Halogen\Form\KeyValue;
use Halogen\Form\PhoneInput;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Icon;
use Halogen\Schema\PanelLayout;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Venue> */
final class VenueResource extends Resource
{
    protected string $model = Venue::class;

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
                ->helperText(__('What organisers need on the night, in the order that they need it: the door code, the Wi-Fi, a contact.'))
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
            TextColumn::make($venue->name)->sortable()->searchable(),
            TextColumn::make($venue->city)->sortable()->searchable(),
            TextColumn::make($venue->capacity)->numeric(0)->suffix(' '.__('seats'))->sortable(),
        ]);
    }

    public function relationManagers(): array
    {
        return [VenueMeetups::class];
    }
}
