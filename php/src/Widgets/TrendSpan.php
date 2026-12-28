<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use Closure;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\Moments;
use Halogen\I18n\Timezone;
use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The buckets of a trend's range, for a reader in a time zone. They start at times on a clock, which are held as times in UTC.
 *
 * @internal
 */
final readonly class TrendSpan
{
    // Past these a chart draws nothing that anyone reads.
    private const int MAX_BUCKETS = 10_000;

    /** @param non-empty-list<CarbonImmutable> $starts */
    private function __construct(
        public Interval $interval,
        private WeekDay $weekStart,
        private DateTimeZone $zone,
        private DateTimeZone $clock,
        private array $starts,
        private CarbonImmutable $end,
        private CarbonImmutable $now,
    ) {}

    /** The last buckets, up to the one that holds the current moment. */
    public static function last(Interval $interval, WeekDay $weekStart, int $count): self
    {
        $now = CarbonImmutable::now(Timezone::current());
        $zone = $now->getTimezone();
        $clock = self::clock($interval, $zone, $now);
        $wall = self::wall($now, $clock);
        $starts = [$start = self::start($wall, $interval, $weekStart)];

        while (count($starts) < $count) {
            $starts[] = $start = self::start($start->subSecond(), $interval, $weekStart);
        }

        return new self($interval, $weekStart, $zone, $clock, array_reverse($starts), self::next($starts[0], $interval), $wall);
    }

    /** From the bucket of the first day to the end of the last one. */
    public static function between(Interval $interval, WeekDay $weekStart, DateTimeInterface $from, DateTimeInterface $to): self
    {
        $now = CarbonImmutable::now(Timezone::current());
        $zone = $now->getTimezone();
        $midnight = fn (DateTimeInterface $day): CarbonImmutable => new CarbonImmutable($day->format('Y-m-d'), 'UTC');
        [$first, $end] = [$midnight($from), $midnight($to)->addDay()];
        $clock = self::clock($interval, $zone, self::at($first, $zone));

        if ($clock !== $zone) {
            [$first, $end] = [self::wall(self::at($first, $zone), $clock), self::wall(self::at($end, $zone), $clock)];
        }

        $starts = [$start = self::start($first, $interval, $weekStart)];

        while (($start = self::next($start, $interval)) < $end) {
            $starts[] = $start;

            if (count($starts) > self::MAX_BUCKETS) {
                throw new LogicException("A trend per {$interval->value} from {$from->format('Y-m-d')} to {$to->format('Y-m-d')} has more than ".self::MAX_BUCKETS.' values. Give it a longer interval.');
            }
        }

        return new self($interval, $weekStart, $zone, $clock, $starts, $end, self::wall($now, $clock));
    }

    /** @return array{CarbonImmutable, CarbonImmutable} The first moment, and the one after the last. */
    public function bounds(): array
    {
        return [self::at($this->starts[0], $this->clock)->setTimezone($this->zone), self::at($this->end, $this->clock)->setTimezone($this->zone)];
    }

    /**
     * Each bucket with the parts that its key has.
     *
     * @param  array<string, list<Part>>  $parts
     * @param  (Closure(string): ?ListUrl<*>)|null  $url
     * @return non-empty-list<TrendValue>
     */
    public function values(Calculation $calculation, array $parts, ?Closure $url = null): array
    {
        return array_map(function (CarbonImmutable $start) use ($calculation, $parts, $url): TrendValue {
            $figure = $calculation->combine($parts[Dialect::key($this->interval, $start)] ?? []) ?? 0;
            $next = self::next($start, $this->interval);
            $isPartial = $start <= $this->now && $this->now < $next;

            return new TrendValue(self::at($start, $this->clock)->setTimezone($this->zone), $this->interval, is_string($figure) ? (float) $figure : $figure, $isPartial, $url === null ? null : $url($this->filter($start, $next)));
        }, $this->starts);
    }

    // What a date filter takes to keep the rows of a bucket: its first and last day, or its first and last minute.
    private function filter(CarbonImmutable $start, CarbonImmutable $next): string
    {
        $until = min($next, $this->end);

        if ($this->clock === $this->zone) {
            return "{$start->format('Y-m-d')}..{$until->subDay()->format('Y-m-d')}";
        }

        $shown = fn (CarbonImmutable $at): string => self::at($at, $this->clock)->setTimezone($this->zone)->format('Y-m-d\TH:i');

        return "{$shown($start)}..{$shown($until->subMinute())}";
    }

    /**
     * The key of the bucket that holds the rows that the engine groups under a key of its own, which is a day of each week
     * and, of a column of days, a time in the reader's zone.
     *
     * @param  Column<*, mixed>  $date
     */
    public function key(string $grouped, Column $date): string
    {
        $isDay = $this->clock !== $this->zone && ModelCast::isDay($date->cast());

        if (! $isDay && $this->interval !== Interval::Week) {
            return $grouped;
        }

        $at = Dialect::start($this->interval, $grouped);

        return Dialect::key($this->interval, self::start($isDay ? self::wall(self::at($at, $this->zone), $this->clock) : $at, $this->interval, $this->weekStart));
    }

    /**
     * The stretches of the range over each of which the clock keeps its distance from the time zone that Eloquent stores the
     * dates in: the time after the last of each as the column holds it, and how many seconds the clock is ahead. None where
     * the two agree.
     *
     * @param  Column<Model, mixed>  $date
     * @return list<array{string, int}>
     */
    public function stretches(Column $date): array
    {
        if (ModelCast::isDay($date->cast())) {
            return [];
        }

        $stored = new DateTimeZone(config()->string('app.timezone'));
        [$start, $end] = array_map(fn (CarbonImmutable $at): int => $at->getTimestamp(), $this->bounds());
        $changes = array_column([...$this->clock->getTransitions($start, $end) ?: [], ...$stored->getTransitions($start, $end) ?: []], 'ts');
        $changes = array_filter([...$changes, $end], fn (int $at): bool => $at > $start && $at <= $end);
        sort($changes);
        $stretches = [];

        foreach ($changes as $until) {
            $at = CarbonImmutable::createFromTimestampUTC($start);
            $offset = $stored->getOffset($at);
            $ahead = $this->clock->getOffset($at) - $offset;

            if ($stretches !== [] && end($stretches)[1] === $ahead) {
                array_pop($stretches);
            }

            // An hour that the stored clock repeats reads as the first, so its change is where that one ends.
            $stretches[] = [Moments::text($date->holder(), CarbonImmutable::createFromTimestampUTC($until + $offset)), $ahead];
            $start = $until;
        }

        return array_any($stretches, fn (array $stretch): bool => $stretch[1] !== 0) ? $stretches : [];
    }

    // The clock that shows midnight where a day starts. An hour starts where the zone shows a whole one by its offset at a
    // moment, so the hour that a change of the clocks repeats is two.
    private static function clock(Interval $interval, DateTimeZone $zone, CarbonImmutable $at): DateTimeZone
    {
        $length = match ($interval) {
            Interval::Minute => 60,
            Interval::Hour => 3600,
            default => null,
        };

        if ($length === null) {
            return $zone;
        }

        return new DateTimeZone(sprintf('+00:%02d', intdiv(($zone->getOffset($at) % $length + $length) % $length, 60)));
    }

    private static function wall(CarbonImmutable $at, DateTimeZone $zone): CarbonImmutable
    {
        return $at->setTimezone($zone)->shiftTimezone('UTC');
    }

    // A time that a change of the clocks skips is the moment after it, by as much, and one that a change repeats the first
    // of the two, which PHP gives west of UTC alone.
    private static function at(CarbonImmutable $wall, DateTimeZone $zone): CarbonImmutable
    {
        $first = $wall->subSeconds($zone->getOffset($wall->subDay()));
        $at = $wall->shiftTimezone($zone);

        return ! self::wall($first, $zone)->equalTo($wall) && self::wall($at, $zone)->equalTo($wall) ? $at : $first;
    }

    private static function start(CarbonImmutable $at, Interval $interval, WeekDay $weekStart): CarbonImmutable
    {
        return match ($interval) {
            Interval::Minute => $at->startOfMinute(),
            Interval::Hour => $at->startOfHour(),
            Interval::Day => $at->startOfDay(),
            Interval::Week => $at->startOfWeek($weekStart->value),
            Interval::Month => $at->startOfMonth(),
            Interval::Year => $at->startOfYear(),
        };
    }

    private static function next(CarbonImmutable $start, Interval $interval): CarbonImmutable
    {
        return match ($interval) {
            Interval::Minute => $start->addMinute(),
            Interval::Hour => $start->addHour(),
            Interval::Day => $start->addDay(),
            Interval::Week => $start->addWeek(),
            Interval::Month => $start->addMonth(),
            Interval::Year => $start->addYear(),
        };
    }
}
