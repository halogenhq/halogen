<?php

declare(strict_types=1);

namespace Halogen\Table;

use Carbon\CarbonImmutable;
use Closure;
use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\DateFilter as Schema;
use Halogen\Schema\DateRange;
use Halogen\Support\Codes;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records whose date falls in a range of days of the page's time zone, either end of which may be open, or in a named one. */
final class DateFilter extends ValueFilter
{
    private ?Closure $query = null;

    private bool $hasTime = false;

    private ?DateRange $default = null;

    /** @param ModelColumn<Model, DateTimeInterface> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** Keeps the records of a query of the host's own for the chosen period. Give it `queryUsing()`. */
    public static function query(string $name): self
    {
        return new self(null, $name);
    }

    /**
     * Keeps the records that match the conditions which the closure adds for the chosen period.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, ChosenPeriod): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /** Takes a time at either end, to the minute. */
    public function time(): self
    {
        $this->hasTime = true;

        return $this;
    }

    /** The range that the list opens on. */
    public function default(DateRange $range): self
    {
        $this->default = $range;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Date];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), default: $this->default ?? Absent::Property, time: $this->hasTime ?: Absent::Property);
    }

    /** @internal */
    public function read(string|array $asked): ?string
    {
        if (is_string($asked) && DateRange::tryFrom($asked) !== null) {
            return $asked;
        }
        $ends = is_string($asked) ? array_map(trim(...), explode('..', $asked)) : [];

        return count($ends) === 2 && $ends !== ['', ''] && array_all($ends, fn (string $end): bool => $end === '' || self::first($end, $this->hasTime) !== null)
            ? implode('..', $ends)
            : null;
    }

    /** @internal */
    public function initial(): ?string
    {
        return $this->default?->value;
    }

    /** @internal */
    public function apply(Builder $query, string|array $value): void
    {
        $period = new ChosenPeriod(...(is_string($value) ? self::period($value, $this->hasTime) : [null, null]));
        if ($this->column === null) {
            $query->where(fn (Builder $query) => $this->query === null ? null : ($this->query)($query, $period));
        } else {
            $period->filter($query, $this->column->name());
        }
    }

    /**
     * @internal The first moment of what the filter asks for, and the first after it. Null for an open end.
     *
     * @return array{DateTimeImmutable|null, DateTimeImmutable|null}
     */
    public static function period(string $value, bool $hasTime): array
    {
        [$from, $until] = array_pad(explode('..', $value, 2), 2, '');
        [$first, $last] = DateRange::tryFrom($value)?->days(CarbonImmutable::now(Timezone::current()), Codes::weekStart(FormattingLocale::current())) ?? [self::first($from, $hasTime), self::first($until, $hasTime)];

        return [$first, $last?->modify(str_contains($until, 'T') ? '+1 minute' : '+1 day')];
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            'has no query to keep: call queryUsing()' => $this->column === null && $this->query === null,
            'keeps a column, so its queryUsing() never runs. Make it with query()' => $this->column !== null && $this->query !== null,
            'keeps a column of days, which has no time(). Remove it' => $this->hasTime && $this->isOfDays(),
        ]));
    }

    private function isOfDays(): bool
    {
        $column = $this->column;

        return $column instanceof ModelColumn && ModelCast::isDay($column->cast());
    }

    /** The first moment of a day or of a minute, or null for text that is neither. */
    private static function first(string $end, bool $hasTime): ?DateTimeImmutable
    {
        if (preg_match('/^(\d{4})-(\d{2})-(\d{2})(T([01]\d|2[0-3]):[0-5]\d)?$/D', $end, $found) !== 1
            || ! checkdate((int) $found[2], (int) $found[3], (int) $found[1])
            || isset($found[4]) && ! $hasTime) {
            return null;
        }

        return new DateTimeImmutable($end, new DateTimeZone(Timezone::current()));
    }
}
