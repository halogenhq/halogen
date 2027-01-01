<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use DateTimeInterface;
use Halogen\Support\WallClock;

/**
 * The days that a stat is given, and as many before them, in the time zone of a moment. Each span goes from its first moment
 * to the one after its last.
 *
 * @internal
 */
final readonly class StatDays
{
    /**
     * @param  array{CarbonImmutable, CarbonImmutable}  $current
     * @param  array{CarbonImmutable, CarbonImmutable}  $previous
     */
    private function __construct(public array $current, public array $previous, public int $length) {}

    /** The days after today are left out, and today ends at the moment. */
    public static function between(DateTimeInterface $from, DateTimeInterface $to, CarbonImmutable $now): self
    {
        [$from, $to, $today] = array_map(fn (DateTimeInterface $at): CarbonImmutable => new CarbonImmutable($at->format('Y-m-d'), 'UTC'), [$from, $to, $now]);
        [$from, $to] = [min($from, $to), max($from, $to)];
        $to = $from <= $today ? min($to, $today) : $to;
        $length = intdiv($to->getTimestamp() - $from->getTimestamp(), 86_400) + 1;
        $midnight = fn (CarbonImmutable $day): CarbonImmutable => WallClock::at($day, $now->getTimezone());
        $start = $midnight($from);
        [$end, $before] = $to->equalTo($today) ? [$now, $now->subDays($length)] : [$midnight($to->addDay()), $start];

        return new self([$start, $end], [$midnight($from->subDays($length)), $before], $length);
    }
}
