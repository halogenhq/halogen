<?php

declare(strict_types=1);

namespace Halogen\I18n;

use DateTimeZone;
use Halogen\PanelDefinition;

/**
 * The time zone that the panel shows its times in.
 *
 * @internal
 */
final class Timezone
{
    /** The user's own, the panel's or the application's. */
    public static function current(): string
    {
        $panel = app()->bound(PanelDefinition::class) ? app(PanelDefinition::class) : null;
        $own = $panel?->timezoneUsing === null ? null : ($panel->timezoneUsing)(request());

        return $own !== null && self::isKnown($own) ? $own : $panel->timezone ?? config()->string('app.timezone');
    }

    public static function isKnown(string $timezone): bool
    {
        return in_array($timezone, DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC), true);
    }
}
