<?php

declare(strict_types=1);

namespace Halogen\Table;

use Carbon\CarbonImmutable;
use Closure;
use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Moments;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\Schema\DateRange;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Halogen\Support\Codes;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Compares a date, or the day of a moment in the user's time zone. */
final class DateConstraint extends Constraint
{
    /** @param ModelColumn<Model, DateTimeInterface> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** Offers the records with a value, and those without one. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /** @internal */
    protected function kind(): QueryConstraintKind
    {
        return QueryConstraintKind::Date;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::IsAfter, QueryOperator::IsBefore, QueryOperator::IsDate, QueryOperator::IsMonth, QueryOperator::IsYear, QueryOperator::IsRange];
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): ?Closure
    {
        $text = count($values) === 1 ? $values[0] : '';
        if ($operator === QueryOperator::IsRange) {
            return $this->inRange(DateRange::tryFrom($text));
        }
        $first = match ($operator) {
            QueryOperator::IsMonth => self::day($text.'-01'),
            QueryOperator::IsYear => self::day($text.'-01-01'),
            default => self::day($text),
        };
        $column = $this->column;
        if ($first === null || ! $column instanceof ModelColumn) {
            return null;
        }
        $end = $first->modify(match ($operator) {
            QueryOperator::IsMonth => '+1 month',
            QueryOperator::IsYear => '+1 year',
            default => '+1 day',
        });

        return fn (Builder $query): mixed => match ($operator) {
            QueryOperator::IsAfter => $query->where($query->qualifyColumn($column->name()), '>=', Moments::written($column, $end)),
            QueryOperator::IsBefore => $query->where($query->qualifyColumn($column->name()), '<', Moments::written($column, $first)),
            default => Moments::keep($query, $column, $first, $end),
        };
    }

    private function inRange(?DateRange $range): ?Closure
    {
        $column = $this->column;
        if ($range === null || ! $column instanceof ModelColumn) {
            return null;
        }
        [$first, $last] = $range->days(CarbonImmutable::now(Timezone::current()), Codes::weekStart(FormattingLocale::current()));

        return function (Builder $query) use ($column, $first, $last): void {
            $name = $query->qualifyColumn($column->name());
            if ($first !== null) {
                $query->where($name, '>=', Moments::written($column, $first));
            }
            if ($last !== null) {
                $query->where($name, '<', Moments::written($column, $last->modify('+1 day')));
            }
        };
    }

    private static function day(string $text): ?DateTimeImmutable
    {
        return preg_match('/^(\d{4})-(\d{2})-(\d{2})$/D', $text, $found) === 1 && (int) $found[1] > 0 && checkdate((int) $found[2], (int) $found[3], (int) $found[1])
            ? new DateTimeImmutable($text, new DateTimeZone(Timezone::current()))
            : null;
    }
}
