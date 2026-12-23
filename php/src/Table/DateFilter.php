<?php

declare(strict_types=1);

namespace Halogen\Table;

use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\DateFilter as Schema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records whose date falls in a range of days of the page's time zone. Either end may be open. */
final class DateFilter extends Filter
{
    private bool $hasTime = false;

    /** @param ModelColumn<Model, DateTimeInterface> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** Takes a time at either end, to the minute. */
    public function time(): self
    {
        $this->hasTime = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Date];
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base(), time: $this->hasTime ?: Absent::Property);
    }

    public function read(string|array $asked): ?string
    {
        $ends = is_string($asked) ? array_map(trim(...), explode('..', $asked)) : [];

        return count($ends) === 2 && $ends !== ['', ''] && array_all($ends, fn (string $end): bool => $end === '' || $this->first($end) !== null)
            ? implode('..', $ends)
            : null;
    }

    public function initial(): null
    {
        return null;
    }

    public function apply(Builder $query, string|array $value): void
    {
        [$from, $until] = explode('..', is_string($value) ? $value : '..', 2);
        $model = $query->getModel();
        $column = $query->qualifyColumn((string) $this->column?->name());
        // SQLite compares dates as text, so a bound has no more digits than what Eloquent stores.
        $stored = fn (DateTimeImmutable $at): string => $this->isOfDays() ? $at->format('Y-m-d') : (string) $model->fromDateTime($at->setTimezone(new DateTimeZone(config()->string('app.timezone'))));

        $first = $this->first($from);
        if ($first !== null) {
            $query->where($column, '>=', $stored($first));
        }
        $last = $this->first($until);
        if ($last !== null) {
            $query->where($column, '<', $stored($last->modify(str_contains($until, 'T') ? '+1 minute' : '+1 day')));
        }
    }

    public function problems(): array
    {
        return $this->hasTime && $this->isOfDays() ? ['keeps a column of days, which has no time(). Remove it'] : [];
    }

    private function isOfDays(): bool
    {
        $column = $this->column;

        return $column instanceof ModelColumn && ModelCast::isDay($column->cast());
    }

    /** The first moment of a day or of a minute, or null for text that is neither. */
    private function first(string $end): ?DateTimeImmutable
    {
        if (preg_match('/^(\d{4})-(\d{2})-(\d{2})(T([01]\d|2[0-3]):[0-5]\d)?$/D', $end, $found) !== 1
            || ! checkdate((int) $found[2], (int) $found[3], (int) $found[1])
            || isset($found[4]) && ! $this->hasTime) {
            return null;
        }

        return new DateTimeImmutable($end, new DateTimeZone(Timezone::current()));
    }
}
