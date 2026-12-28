<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\ModelCast;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Compares a number. */
final class NumberConstraint extends Constraint
{
    /** @param ModelColumn<Model, int|float|string> $column */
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
        return QueryConstraintKind::Number;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::IsMin, QueryOperator::IsMax, QueryOperator::Equals];
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): ?Closure
    {
        $number = count($values) === 1 ? self::written($values[0]) : null;
        if ($number === null) {
            return null;
        }
        $sign = match ($operator) {
            QueryOperator::IsMin => '>=',
            QueryOperator::IsMax => '<=',
            default => '=',
        };
        $column = $this->column;
        assert($column instanceof ModelColumn);
        if (! ModelCast::isInteger($column->cast())) {
            return function (Builder $query) use ($column, $sign, $number): void {
                Dialect::whereNumber($query, $column->name(), $sign, $number);
            };
        }
        $whole = self::whole($number, $sign);

        return function (Builder $query) use ($column, $sign, $whole): void {
            $name = $query->qualifyColumn($column->name());
            // A bound that no integer is past leaves every record with a value, or none.
            is_int($whole) ? Dialect::whereNumber($query, $column->name(), $sign, (string) $whole) : $query->whereColumn($name, $whole ? '=' : '!=', $name);
        };
    }

    /** The number in digits alone, or null for text that is none. */
    private static function written(string $text): ?string
    {
        if (preg_match('/^[+-]?\d{1,60}(\.\d{1,60})?$/D', $text) === 1) {
            return ltrim($text, '+');
        }

        return is_numeric($text) && abs((float) $text) < 1e30 ? rtrim(rtrim(number_format((float) $text, 15, '.', ''), '0'), '.') : null;
    }

    /** The integer that the comparison asks for, or whether an integer always passes it. */
    private static function whole(string $number, string $sign): int|bool
    {
        [$digits, $fraction] = explode('.', $number) + [1 => ''];
        $isNegative = str_starts_with($digits, '-');
        $digits = ltrim($digits, '-0');
        $whole = filter_var(($isNegative && $digits !== '' ? '-' : '').($digits === '' ? '0' : $digits), FILTER_VALIDATE_INT);
        if ($whole === false) {
            return $sign === '>=' && $isNegative || $sign === '<=' && ! $isNegative;
        }
        if (trim($fraction, '0') === '') {
            return $whole;
        }

        return match ($sign) {
            '>=' => $isNegative ? $whole : ($whole === PHP_INT_MAX ? false : $whole + 1),
            '<=' => $isNegative ? ($whole === PHP_INT_MIN ? false : $whole - 1) : $whole,
            default => false,
        };
    }
}
