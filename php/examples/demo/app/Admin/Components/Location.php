<?php

declare(strict_types=1);

namespace App\Admin\Components;

use App\Models\Venue;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Table\CustomColumn;

/** A venue's coordinates, linked to the map. */
final class Location
{
    /** @param Column<Venue, mixed> $column */
    public static function column(Column $column): CustomColumn
    {
        return CustomColumn::make($column, 'LocationColumn')->props(self::props(15));
    }

    /** @param Column<Venue, mixed> $column */
    public static function entry(Column $column): CustomEntry
    {
        return CustomEntry::make($column, 'LocationEntry')->props(self::props(16));
    }

    /** @return array{zoom: int, openMap: string, noLocation: string} */
    private static function props(int $zoom): array
    {
        return ['zoom' => $zoom, 'openMap' => __('Open the map at :place'), 'noLocation' => __('No location')];
    }
}
