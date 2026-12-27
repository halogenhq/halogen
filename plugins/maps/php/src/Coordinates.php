<?php

declare(strict_types=1);

namespace Halogen\Maps;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Form\CustomLayout;
use Halogen\Form\TextInput;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * A place that two columns of numbers hold, for a form, a filter, an entry and a column:
 *
 *     Coordinates::make($venue->latitude, $venue->longitude)->center(21.0285, 105.8542)->picker()
 */
final class Coordinates
{
    private ?string $label = null;

    /** @var array{lat: float, lng: float}|null */
    private ?array $center = null;

    private int $zoom = 13;

    private bool $isRequired = false;

    private bool $isDisabled = false;

    private ?string $editAbility = null;

    /**
     * @param  Column<Model|Input, float|int|string>  $latitude
     * @param  Column<Model|Input, float|int|string>  $longitude
     */
    private function __construct(private readonly Column $latitude, private readonly Column $longitude) {}

    /**
     * @param  Column<Model|Input, float|int|string>  $latitude
     * @param  Column<Model|Input, float|int|string>  $longitude
     */
    public static function make(Column $latitude, Column $longitude): self
    {
        return new self($latitude, $longitude);
    }

    /** "Location", unless set. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** Where the picker's map starts while there is no place. The world, unless set. */
    public function center(float $latitude, float $longitude): self
    {
        if (abs($latitude) > 90 || abs($longitude) > 180) {
            throw new LogicException("Coordinates::center(): [{$latitude}, {$longitude}] is no place. A latitude is within 90 degrees and a longitude within 180.");
        }
        $this->center = ['lat' => $latitude, 'lng' => $longitude];

        return $this;
    }

    /** From 0, the world, to 19, a building. 13 shows a district, unless set. */
    public function zoom(int $zoom): self
    {
        if ($zoom < 0 || $zoom > 19) {
            throw new LogicException("Coordinates::zoom(): {$zoom} isn't between 0 and 19.");
        }
        $this->zoom = $zoom;

        return $this;
    }

    public function required(): self
    {
        $this->isRequired = true;

        return $this;
    }

    /** Shows the place in the form and lets nobody change it there. */
    public function disabled(): self
    {
        $this->isDisabled = true;

        return $this;
    }

    /** Lets those change the place whom the ability of the model's policy allows, and shows it to everyone else. */
    public function editableFor(string $ability): self
    {
        $this->editAbility = $ability;

        return $this;
    }

    /** A map around the inputs of the two columns. A click on it fills them. */
    public function picker(): CustomLayout
    {
        return CustomLayout::make(Maps::PICKER)
            ->props([
                'label' => $this->shownLabel(),
                'latitude' => $this->latitude->name(),
                'longitude' => $this->longitude->name(),
                'map' => $this->map([
                    'pick' => __('Map: click to place the pin'),
                    'pin' => __('Put the pin at the center'),
                    'up' => __('Move up'),
                    'down' => __('Move down'),
                    'left' => __('Move left'),
                    'right' => __('Move right'),
                    'failed' => __("The map can't load. Type the coordinates instead."),
                ]),
            ])
            ->schema([
                $this->input($this->latitude, $this->longitude, 90)->label(__('Latitude')),
                $this->input($this->longitude, $this->latitude, 180)->label(__('Longitude')),
            ]);
    }

    /** A map of the record's place, over a link that opens it. */
    public function entry(string $name): CustomEntry
    {
        return CustomEntry::computed($name, Maps::ENTRY, $this->placeOf(...))
            ->label($this->shownLabel())
            ->props([
                'link' => app(Maps::class)->link,
                'none' => __('No location'),
                'map' => $this->map(['failed' => __("The map can't load.")]),
            ]);
    }

    /** The record's coordinates, with a link that opens the place. */
    public function column(string $name): TextColumn
    {
        $link = app(Maps::class)->link;

        return TextColumn::computed($name, fn (Model $record): ?string => self::written($this->placeOf($record), '{lat}, {lng}'))
            ->label($this->shownLabel())
            ->placeholder(__('No location'))
            ->urlUsing(fn (Model $record): ?string => self::written($this->placeOf($record), $link))
            ->openUrlInNewTab();
    }

    /**
     * @param  Column<Model|Input, float|int|string>  $column
     * @param  Column<Model|Input, float|int|string>  $other
     */
    private function input(Column $column, Column $other, int $bound): TextInput
    {
        $input = TextInput::make($column)->minValue(-$bound)->maxValue($bound);
        $this->isRequired ? $input->required() : $input->requiredWith($other)->withoutRequiredMark();
        if ($this->isDisabled) {
            $input->disabled();
        }

        return $this->editAbility === null ? $input : $input->editableFor($this->editAbility);
    }

    private function shownLabel(): string
    {
        return $this->label ?? __('Location');
    }

    /**
     * @param  array<string, string>  $labels
     * @return array<string, mixed>
     */
    private function map(array $labels): array
    {
        $plugin = app(Maps::class);

        return [
            'tiles' => ['url' => $plugin->tiles, 'attribution' => $plugin->attribution],
            'center' => $this->center,
            'zoom' => $this->zoom,
            'labels' => [
                'map' => __('Map'),
                'zoomIn' => __('Zoom in'),
                'zoomOut' => __('Zoom out'),
                ...$labels,
            ],
        ];
    }

    /** @return array{lat: float, lng: float}|null */
    private function placeOf(Model $record): ?array
    {
        [$latitude, $longitude] = [$record->getAttribute($this->latitude->name()), $record->getAttribute($this->longitude->name())];
        $isPlace = is_numeric($latitude) && is_numeric($longitude) && abs((float) $latitude) <= 90 && abs((float) $longitude) <= 180;

        return $isPlace ? ['lat' => (float) $latitude, 'lng' => (float) $longitude] : null;
    }

    /** @param array{lat: float, lng: float}|null $place */
    private static function written(?array $place, string $template): ?string
    {
        return $place === null ? null : strtr($template, ['{lat}' => self::decimal($place['lat']), '{lng}' => self::decimal($place['lng'])]);
    }

    // PHP writes a small float with an exponent, which no map reads.
    private static function decimal(float $degrees): string
    {
        return rtrim(rtrim(sprintf('%.7F', $degrees), '0'), '.');
    }
}
