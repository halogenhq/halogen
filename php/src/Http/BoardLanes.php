<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\SelectOption;
use Halogen\Table\Board;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns of a board that the user sees. Those of related records are the ones that they list.
 *
 * @internal
 */
final readonly class BoardLanes
{
    public function __construct(private RelatedRecords $related) {}

    /** @return list<BoardLane> */
    public function of(Board $board): array
    {
        $offered = $board->offeredRecords();
        $related = $offered === null || $this->related->resourceOf($offered) === null ? [] : $this->related->options($offered, null);

        return [
            ...array_map(fn (?string $value): BoardLane => new BoardLane($value), $board->values()),
            ...array_map(fn (SelectOption $option): BoardLane => new BoardLane($option->value, $option->label), $related),
        ];
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<BoardLane>  $lanes
     */
    public static function keep(Builder $query, Board $board, array $lanes): void
    {
        $column = $query->qualifyColumn($board->column->name());
        $values = array_values(array_filter(array_map(fn (BoardLane $lane): ?string => $lane->value, $lanes), is_string(...)));
        $query->where(function (Builder $query) use ($column, $values, $lanes): void {
            $query->whereIn($column, $values);
            if (count($values) < count($lanes)) {
                $query->orWhereNull($column);
            }
        });
    }
}
