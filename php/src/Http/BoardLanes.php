<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\PlannerRow;
use Halogen\Schema\PlannerView;
use Halogen\Schema\SelectOption;
use Halogen\Table\Board;
use Halogen\Table\Planner;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns of a board or the rows of a planner that the user sees. Those of related records are the ones that they list.
 *
 * @internal
 */
final readonly class BoardLanes
{
    public function __construct(private RelatedRecords $related) {}

    /** @return list<BoardLane> */
    public function of(Board|Planner $layout): array
    {
        $offered = $layout->offeredRecords();
        $related = $offered === null || $this->related->resourceOf($offered) === null ? [] : $this->related->options($offered, null);

        return [
            ...array_map(fn (?string $value): BoardLane => new BoardLane($value), $layout->values()),
            ...array_map(fn (SelectOption $option): BoardLane => new BoardLane($option->value, $option->label), $related),
        ];
    }

    /**
     * The rows of a planner, with the time of its days that each isn't free.
     *
     * @return list<PlannerRow>
     */
    public function rows(Planner $planner, PlannerView $view, string $date): array
    {
        $lanes = $this->of($planner);
        $unavailable = $planner->unavailable(array_values(array_filter(array_map(fn (BoardLane $lane): ?string => $lane->value, $lanes), is_string(...))), $view, $date);

        return array_map(fn (BoardLane $lane): PlannerRow => new PlannerRow(
            $lane->value,
            label: $lane->label ?? Absent::Property,
            unavailable: $lane->value === null ? Absent::Property : $unavailable[$lane->value] ?? Absent::Property,
        ), $lanes);
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  Column<Model, mixed>  $by
     * @param  list<BoardLane>  $lanes
     */
    public static function keep(Builder $query, Column $by, array $lanes): void
    {
        $column = $query->qualifyColumn($by->name());
        $values = array_values(array_filter(array_map(fn (BoardLane $lane): ?string => $lane->value, $lanes), is_string(...)));
        $query->where(function (Builder $query) use ($column, $values, $lanes): void {
            $query->whereIn($column, $values);
            if (count($values) < count($lanes)) {
                $query->orWhereNull($column);
            }
        });
    }
}
