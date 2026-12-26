<?php

declare(strict_types=1);

namespace App\Admin\Components;

use App\Admin\Filters\Near;
use App\Models\Venue;
use App\Rules\Coordinates;
use Halogen\Eloquent\Column;
use Halogen\Form\CustomField;

final class MapPicker
{
    /**
     * @param  Column<Venue|Near, mixed>  $column
     * @param  array{float, float}  $center  The latitude and the longitude that it starts from, and goes back to.
     */
    public static function make(Column $column, array $center, int $zoom): CustomField
    {
        return CustomField::make($column, 'MapPicker')->rules([new Coordinates])->props([
            'center' => $center,
            'zoom' => $zoom,
            'map' => __('Map: click to place the pin'),
            'latitude' => __('Latitude'),
            'lat' => __('Lat'),
            'longitude' => __('Longitude'),
            'lng' => __('Lng'),
            'useCenter' => __('Use the center'),
        ]);
    }
}
