<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Brick\Math\BigDecimal;
use Brick\Math\RoundingMode;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Table\DecimalAverage;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder as QueryBuilder;
use InvalidArgumentException;

/**
 * A figure over a column of a query's rows, the same number on every engine.
 *
 * @internal
 */
final readonly class Calculation
{
    private const int AVERAGE_SCALE = 20;

    // The largest that a browser reads exactly.
    private const int SAFE_INTEGER = 9_007_199_254_740_991;

    /** @param Column<Model, mixed>|null $column None for a count. */
    public function __construct(private Figure $figure, private ?Column $column = null)
    {
        $kind = ValueKind::ofCast((string) $column?->cast());

        if ($column !== null && $kind !== null && $kind !== ValueKind::Number) {
            throw new InvalidArgumentException("[{$column->name()}] of {$column->model()} is {$kind->value}, and a figure adds up numbers.");
        }
    }

    /** @param Builder<*> $query */
    public function value(Builder $query): int|float|string|null
    {
        $row = $this->rows($query)->selectRaw($this->sql())->first();

        return $this->combine([self::part($row)]);
    }

    /**
     * The rows with what the figure reads of each, and the columns that group them.
     *
     * @param  Builder<*>  $query
     * @param  array<string, string>  $columns  Those of the model, by the name that each gets.
     */
    public function rows(Builder $query, array $columns = []): QueryBuilder
    {
        $columns['halogen_value'] = $this->column?->name() ?? $query->getModel()->getKeyName();
        $selected = array_map(fn (string $column, string $name): string => "{$query->qualifyColumn($column)} as {$name}", $columns, array_keys($columns));
        $rows = (clone $query)->select($selected);
        $base = $rows->toBase();

        // The order changes which rows a limit keeps, and nothing else.
        return $query->getQuery()->newQuery()->fromSub($base->limit === null ? $base->reorder() : $base, 'halogen_rows');
    }

    /** @return literal-string */
    public function sql(): string
    {
        return match ($this->figure) {
            Figure::Count => 'count(*) as halogen_amount, count(*) as halogen_count',
            // An engine's own average of a decimal may be a float, which holds about 15 of its digits.
            Figure::Sum, Figure::Average => 'sum(halogen_value) as halogen_amount, count(halogen_value) as halogen_count',
            Figure::Min => 'min(halogen_value) as halogen_amount, count(halogen_value) as halogen_count',
            Figure::Max => 'max(halogen_value) as halogen_amount, count(halogen_value) as halogen_count',
        };
    }

    public static function part(?object $row): Part
    {
        return Part::read($row->halogen_amount ?? null, $row->halogen_count ?? null);
    }

    /**
     * The figure of all the groups together. Of no value, a count and a sum are zero, and the others nothing.
     *
     * @param  list<Part>  $parts
     */
    public function combine(array $parts): int|float|string|null
    {
        $count = array_sum(array_map(fn (Part $part): int => $part->count, $parts));
        $amounts = array_values(array_filter(array_map(fn (Part $part): ?BigDecimal => $part->amount, $parts)));

        if ($this->figure === Figure::Count) {
            return $count;
        }

        if ($amounts === []) {
            return $this->figure === Figure::Sum ? $this->shown(BigDecimal::zero()) : null;
        }

        return match ($this->figure) {
            Figure::Sum => $this->shown(BigDecimal::sum(...$amounts)),
            Figure::Average => $this->average(BigDecimal::sum(...$amounts), $count),
            Figure::Min => $this->shown(BigDecimal::min(...$amounts)),
            Figure::Max => $this->shown(BigDecimal::max(...$amounts)),
        };
    }

    private function average(BigDecimal $sum, int $count): string|float
    {
        $scale = $this->scale();

        return $scale === null
            ? $sum->dividedBy($count, self::AVERAGE_SCALE, RoundingMode::HalfUp)->toFloat()
            : DecimalAverage::of((string) $sum->toScale($scale, RoundingMode::HalfUp), $count);
    }

    /** An exact decimal, or a whole number that JSON can't hold, goes over the wire as text. */
    private function shown(BigDecimal $amount): int|float|string
    {
        $scale = $this->scale();

        if ($scale !== null) {
            return (string) $amount->toScale($scale, RoundingMode::HalfUp);
        }

        if (in_array(strtolower((string) $this->column?->cast()), ['real', 'float', 'double'], true)) {
            return $amount->toFloat();
        }

        $text = (string) $amount->strippedOfTrailingZeros();
        $whole = filter_var($text, FILTER_VALIDATE_INT, ['options' => ['min_range' => -self::SAFE_INTEGER, 'max_range' => self::SAFE_INTEGER]]);

        return $whole === false ? $text : $whole;
    }

    /** @param Column<Model, mixed> $column */
    public static function isExact(Column $column): bool
    {
        return (new self(Figure::Sum, $column))->scale() !== null;
    }

    /** @return int<0, max>|null */
    private function scale(): ?int
    {
        $cast = $this->column === null ? null : ModelCast::of($this->column->holder(), $this->column->name());

        return preg_match('/^decimal:(\d+)$/', (string) $cast, $found) === 1 ? max(0, (int) $found[1]) : null;
    }
}
