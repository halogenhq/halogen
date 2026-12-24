<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use DateTimeInterface;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\Moments;
use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * A figure of a query's rows over time, by the last 30 days unless it says otherwise. Its days start in the application's
 * time zone, the one that Eloquent stores the dates in.
 *
 * @template TModel of Model
 */
final class Trend
{
    // Past these a chart draws nothing that anyone reads.
    private const int MAX_BUCKETS = 10_000;

    private Interval $interval = Interval::Day;

    private WeekDay $weekStart = WeekDay::Monday;

    private int $last = 30;

    /** @var array{CarbonImmutable, CarbonImmutable}|null */
    private ?array $between = null;

    /**
     * @param  Builder<TModel>  $query
     * @param  Column<TModel, DateTimeInterface>  $date
     */
    private function __construct(private readonly Builder $query, private readonly Column $date) {}

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, DateTimeInterface>  $date  What each row counts in the bucket of.
     * @return self<TOf>
     */
    public static function of(Builder $query, Column $date): self
    {
        return new self($query, $date);
    }

    /** @return $this */
    public function per(Interval $interval): self
    {
        $this->interval = $interval;

        return $this;
    }

    /** @return $this */
    public function firstDayOfWeek(WeekDay $day): self
    {
        $this->weekStart = $day;

        return $this;
    }

    /**
     * That many buckets, up to the one that holds the current moment.
     *
     * @return $this
     */
    public function last(int $count): self
    {
        [$this->last, $this->between] = [max($count, 1), null];

        return $this;
    }

    /**
     * From the bucket of the first day to the end of the last one.
     *
     * @return $this
     */
    public function between(DateTimeInterface $from, DateTimeInterface $to): self
    {
        $days = [CarbonImmutable::instance($from), CarbonImmutable::instance($to)];
        $this->between = $days[0] > $days[1] ? [$days[1], $days[0]] : $days;

        return $this;
    }

    /** @return non-empty-list<TrendValue> */
    public function count(): array
    {
        return $this->values(new Calculation(Figure::Count));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return non-empty-list<TrendValue>
     */
    public function sum(Column $column): array
    {
        return $this->values(new Calculation(Figure::Sum, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return non-empty-list<TrendValue>
     */
    public function avg(Column $column): array
    {
        return $this->values(new Calculation(Figure::Average, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return non-empty-list<TrendValue>
     */
    public function min(Column $column): array
    {
        return $this->values(new Calculation(Figure::Min, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return non-empty-list<TrendValue>
     */
    public function max(Column $column): array
    {
        return $this->values(new Calculation(Figure::Max, $column));
    }

    /**
     * @internal
     *
     * @return non-empty-list<TrendValue>
     */
    public function values(Calculation $calculation): array
    {
        $now = CarbonImmutable::now(config()->string('app.timezone'));
        [$starts, $end] = $this->buckets($now);
        $parts = [];

        foreach ($this->rows($calculation, $starts[0], $end) as [$key, $part]) {
            $parts[$key][] = $part;
        }

        return $this->combined($calculation, $starts, $now, $parts);
    }

    /**
     * The figures of each owner that has a row, by its key.
     *
     * @internal
     *
     * @param  string  $owner  The qualified column that holds the key.
     * @return array<array-key, non-empty-list<int|float>>
     */
    public function byOwner(Calculation $calculation, string $owner): array
    {
        $now = CarbonImmutable::now(config()->string('app.timezone'));
        [$starts, $end] = $this->buckets($now);
        $parts = [];

        foreach ($this->rows($calculation, $starts[0], $end, $owner) as [$key, $part, $of]) {
            $parts[$of][$key][] = $part;
        }

        return array_map(fn (array $of): array => array_map(fn (TrendValue $value): int|float => $value->value, $this->combined($calculation, $starts, $now, $of)), $parts);
    }

    /**
     * @param  non-empty-list<CarbonImmutable>  $starts
     * @param  array<string, list<Part>>  $parts  By the key of their bucket.
     * @return non-empty-list<TrendValue>
     */
    private function combined(Calculation $calculation, array $starts, CarbonImmutable $now, array $parts): array
    {
        $values = [];

        foreach ($starts as $at => $start) {
            // The hour that a clock turned back repeats is stored as the first, whose bucket has the rows of both.
            $key = $this->key($start);
            $figure = $calculation->combine($parts[$key] ?? []) ?? 0;
            unset($parts[$key]);
            $isPartial = $start <= $now && $now < ($starts[$at + 1] ?? $this->next($start));
            $values[] = new TrendValue($start, $this->interval, is_string($figure) ? (float) $figure : $figure, $isPartial);
        }

        return $values;
    }

    /** @return iterable<array{string, Part, array-key}> By the key of the bucket that holds them, with that of their owner. */
    private function rows(Calculation $calculation, CarbonImmutable $from, CarbonImmutable $to, ?string $owner = null): iterable
    {
        $groups = $owner === null ? [] : ['halogen_owner'];
        $rows = $calculation->rows(Moments::between($this->query, $this->date, $from, $to), ['halogen_at' => $this->date->name(), ...($owner === null ? [] : ['halogen_owner' => $owner])]);
        $buckets = $rows->newQuery()->fromSub($rows->select(['halogen_value', ...$groups])->selectRaw(Dialect::bucket($this->query, $this->interval).' as halogen_bucket'), 'halogen_buckets');
        $groups[] = 'halogen_bucket';

        foreach ($buckets->select($groups)->selectRaw($calculation->sql())->groupBy($groups)->get() as $row) {
            [$bucket, $of] = [$row->halogen_bucket ?? null, $row->halogen_owner ?? ''];
            assert(is_string($bucket) && (is_int($of) || is_string($of)));

            yield [$this->interval === Interval::Week ? $this->key($this->start(CarbonImmutable::parse($bucket, $from->getTimezone()))) : $bucket, Calculation::part($row), $of];
        }
    }

    /** @return array{non-empty-list<CarbonImmutable>, CarbonImmutable} Where each bucket starts, and where the last one ends. */
    private function buckets(CarbonImmutable $now): array
    {
        if ($this->between === null) {
            $starts = [$start = $this->start($now)];

            while (count($starts) < $this->last) {
                $starts[] = $start = $this->previous($start);
            }

            return [array_reverse($starts), $this->next($starts[0])];
        }

        [$from, $to] = array_map(fn (CarbonImmutable $day): CarbonImmutable => $now->setDate($day->year, $day->month, $day->day)->startOfDay(), $this->between);
        $end = $to->addDay();
        $starts = [$start = $this->start($from)];

        while (($start = $this->next($start)) < $end) {
            $starts[] = $start;

            if (count($starts) > self::MAX_BUCKETS) {
                throw new LogicException("A trend per {$this->interval->value} from {$from->toDateString()} to {$to->toDateString()} has more than ".self::MAX_BUCKETS.' values. Give it a longer interval.');
            }
        }

        return [$starts, $end];
    }

    private function start(CarbonImmutable $at): CarbonImmutable
    {
        return match ($this->interval) {
            Interval::Minute => $at->startOfMinute(),
            Interval::Hour => $at->startOfHour(),
            Interval::Day => $at->startOfDay(),
            Interval::Week => $at->startOfWeek($this->weekStart->value),
            Interval::Month => $at->startOfMonth(),
            Interval::Year => $at->startOfYear(),
        };
    }

    private function previous(CarbonImmutable $start): CarbonImmutable
    {
        return match ($this->interval) {
            // An hour is one of the clock's twice as it turns back.
            Interval::Minute => $start->subMinute(),
            Interval::Hour => $start->subHour(),
            default => $this->start($start->subDay()),
        };
    }

    private function next(CarbonImmutable $start): CarbonImmutable
    {
        return match ($this->interval) {
            Interval::Minute => $start->addMinute(),
            Interval::Hour => $start->addHour(),
            Interval::Day => $start->addDay(),
            Interval::Week => $start->addWeek(),
            Interval::Month => $start->addMonth(),
            Interval::Year => $start->addYear(),
        };
    }

    private function key(CarbonImmutable $start): string
    {
        return $start->format(match ($this->interval) {
            Interval::Minute => 'Y-m-d H:i',
            Interval::Hour => 'Y-m-d H',
            Interval::Day, Interval::Week => 'Y-m-d',
            Interval::Month => 'Y-m',
            Interval::Year => 'Y',
        });
    }
}
