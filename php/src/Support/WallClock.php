<?php

declare(strict_types=1);

namespace Halogen\Support;

use Carbon\CarbonImmutable;
use DateTimeZone;

/**
 * What the clocks of a time zone show, as a time in UTC.
 *
 * @internal
 */
final readonly class WallClock
{
    public static function of(CarbonImmutable $at, DateTimeZone $zone): CarbonImmutable
    {
        return $at->setTimezone($zone)->shiftTimezone('UTC');
    }

    // A time that a change of the clocks skips is the moment after it, by as much, and one that a change repeats the first
    // of the two, which PHP gives west of UTC alone.
    public static function at(CarbonImmutable $wall, DateTimeZone $zone): CarbonImmutable
    {
        $first = $wall->subSeconds($zone->getOffset($wall->subDay()));
        $at = $wall->shiftTimezone($zone);

        return ! self::of($first, $zone)->equalTo($wall) && self::of($at, $zone)->equalTo($wall) ? $at : $first;
    }
}
