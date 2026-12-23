<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\Schema\SortLevel;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** A level of a list's default sort. */
final readonly class Sort
{
    /** @param ModelColumn<Model, mixed>|Aggregate $column */
    private function __construct(public ModelColumn|Aggregate $column, public SortDirection $direction) {}

    /** @param ModelColumn<Model, mixed> $column */
    public static function ascending(ModelColumn $column): self
    {
        return new self($column, SortDirection::Ascending);
    }

    /** @param ModelColumn<Model, mixed> $column */
    public static function descending(ModelColumn $column): self
    {
        return new self($column, SortDirection::Descending);
    }

    /**
     * By how many related records each has, which a `TextColumn::count()` of the list shows.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation, SortDirection $direction = SortDirection::Descending): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation), $direction);
    }

    /** @internal */
    public function level(): SortLevel
    {
        return new SortLevel($this->direction === SortDirection::Descending, $this->column->name());
    }
}
