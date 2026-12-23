<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;

/** @internal */
final class ByValue
{
    /**
     * One wire object for each value. An array's key can't be a boolean, and PHP turns the digits of a text into a number.
     *
     * @template TShown
     * @template TObject of object
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed  $column
     * @param  array<TShown>  $shown
     * @param  callable(mixed, TShown): TObject  $make
     * @return list<TObject>|Absent
     */
    public static function of(Column|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $column, array $shown, callable $make): array|Absent
    {
        $cast = $column instanceof Column ? $column->cast() : null;
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        $values = array_map(fn (int|string $key): mixed => match ($kind) {
            ValueKind::Boolean => (bool) $key,
            ValueKind::Text => ModelCast::isIntegerEnum((string) $cast) ? $key : (string) $key,
            default => $key,
        }, array_keys($shown));

        return $shown === [] ? Absent::Property : array_map($make, $values, array_values($shown));
    }
}
