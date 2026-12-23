<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonInterval;
use DateInterval;
use DateTimeInterface;
use Halogen\Schema\DateFormat;
use Halogen\Schema\FormattedValue;
use Halogen\Schema\ValueFormatBytes;
use Halogen\Schema\ValueFormatDuration;
use Halogen\Schema\ValueFormatMoment;
use Illuminate\Support\Facades\Date;

/** A value that the browser writes in the user's language, and a moment in their time zone. */
final readonly class Formatted
{
    private function __construct(
        /** @internal */
        public FormattedValue $value,
    ) {}

    /** As in "Mar 4, 2026". */
    public static function date(DateTimeInterface $at): self
    {
        return self::moment($at, DateFormat::Date);
    }

    /** As in "Mar 4, 2026, 2:30 PM". */
    public static function dateTime(DateTimeInterface $at): self
    {
        return self::moment($at, DateFormat::DateTime);
    }

    /** As in "2:30 PM". */
    public static function time(DateTimeInterface $at): self
    {
        return self::moment($at, DateFormat::Time);
    }

    /** As in "3 hours ago". */
    public static function since(DateTimeInterface $at): self
    {
        return self::moment($at, DateFormat::Since);
    }

    /** In units of 1,000, as in "1.2 GB". */
    public static function bytes(int $bytes): self
    {
        return new self(new FormattedValue(new ValueFormatBytes, $bytes));
    }

    /** As in "1 min, 30 sec". */
    public static function duration(DateInterval|int|float $seconds): self
    {
        $seconds = $seconds instanceof DateInterval ? CarbonInterval::instance($seconds)->totalSeconds : $seconds;

        return new self(new FormattedValue(new ValueFormatDuration, $seconds));
    }

    private static function moment(DateTimeInterface $at, DateFormat $format): self
    {
        return new self(new FormattedValue(new ValueFormatMoment($format), Date::instance($at)->utc()->toIso8601ZuluString()));
    }
}
