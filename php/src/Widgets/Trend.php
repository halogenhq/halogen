<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\WeekDay;
use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\Moments;
use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * A figure of a query's rows over time, by the last 30 days unless it says otherwise. A day, a week, a month and a year
 * start at a midnight of the time zone that the page shows its dates in, as the ranges of a stat do.
 *
 * @template TModel of Model
 */
final class Trend
{
    private Interval $interval = Interval::Day;

    private WeekDay $weekStart = WeekDay::Monday;

    private int $last = 30;

    /** @var array{DateTimeInterface, DateTimeInterface}|null */
    private ?array $between = null;

    /** @var (Closure(string): ?ListUrl<*>)|null */
    private ?Closure $url = null;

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
        $this->between = $from > $to ? [$to, $from] : [$from, $to];

        return $this;
    }

    /**
     * Links each value to the records of its bucket, in a list that the user may see. The callback takes the days as a
     * `DateFilter` does, as `2026-12-01..2026-12-07`, or for a minute or an hour, the times, as
     * `2026-12-01T09:00..2026-12-01T09:59`, which a filter with a time takes.
     *
     * @param  Closure(string): ?ListUrl<*>  $url
     * @return $this
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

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
        $span = $this->span();
        $parts = [];

        foreach ($this->rows($calculation, $span) as [$key, $part]) {
            $parts[$key][] = $part;
        }

        return $span->values($calculation, $parts, $this->url);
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
        $span = $this->span();
        $parts = [];

        foreach ($this->rows($calculation, $span, $owner) as [$key, $part, $of]) {
            $parts[$of][$key][] = $part;
        }

        return array_map(fn (array $of): array => array_map(fn (TrendValue $value): int|float => $value->value, $span->values($calculation, $of)), $parts);
    }

    private function span(): TrendSpan
    {
        return $this->between === null
            ? TrendSpan::last($this->interval, $this->weekStart, $this->last)
            : TrendSpan::between($this->interval, $this->weekStart, ...$this->between);
    }

    /** @return iterable<array{string, Part, array-key}> By the key of the bucket that holds them, with that of their owner. */
    private function rows(Calculation $calculation, TrendSpan $span, ?string $owner = null): iterable
    {
        $groups = $owner === null ? [] : ['halogen_owner'];
        $rows = $calculation->rows(Moments::between($this->query, $this->date, ...$span->bounds()), ['halogen_at' => $this->date->name(), ...($owner === null ? [] : ['halogen_owner' => $owner])]);
        [$bucket, $bindings] = Dialect::bucket($this->query, $this->interval, $span->stretches($this->date));
        $buckets = $rows->newQuery()->fromSub($rows->select(['halogen_value', ...$groups, $bucket])->addBinding($bindings, 'select'), 'halogen_buckets');
        $groups[] = 'halogen_bucket';

        foreach ($buckets->select($groups)->selectRaw($calculation->sql())->groupBy($groups)->get() as $row) {
            [$bucket, $of] = [$row->halogen_bucket ?? null, $row->halogen_owner ?? ''];
            assert(is_string($bucket) && (is_int($of) || is_string($of)));

            yield [$span->key($bucket, $this->date), Calculation::part($row), $of];
        }
    }
}
