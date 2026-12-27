<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Schema\SortLevel;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** A level of a list's default sort. */
final readonly class Sort
{
    /** @param ModelColumn<Model, mixed>|Aggregate|null $column */
    private function __construct(
        /** @internal */
        public ModelColumn|Aggregate|null $column,
        /** @internal */
        public SortDirection $direction,
        /** @internal */
        public string $name,
        /** @internal */
        public ?Closure $order = null,
    ) {}

    /** @param ModelColumn<Model, mixed> $column */
    public static function ascending(ModelColumn $column): self
    {
        return new self($column, SortDirection::Ascending, $column->name());
    }

    /** @param ModelColumn<Model, mixed> $column */
    public static function descending(ModelColumn $column): self
    {
        return new self($column, SortDirection::Descending, $column->name());
    }

    /**
     * An order of the host's own, which the query string names as it does a column.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, SortDirection): mixed  $order
     */
    public static function using(string $name, Closure $order, SortDirection $direction = SortDirection::Ascending): self
    {
        return new self(null, $direction, $name, $order);
    }

    /**
     * By how many related records each has, which a `TextColumn::count()` of the list shows.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation, SortDirection $direction = SortDirection::Descending): self
    {
        return self::total(AggregateFunction::Count, $relation, $direction);
    }

    /**
     * By the sum of a related column, which a `TextColumn::sum()` of the list shows.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    public static function sum(RelatedColumn $column, SortDirection $direction = SortDirection::Descending): self
    {
        return self::total(AggregateFunction::Sum, $column, $direction);
    }

    /**
     * By the average of a related column, which a `TextColumn::avg()` of the list shows.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    public static function avg(RelatedColumn $column, SortDirection $direction = SortDirection::Descending): self
    {
        return self::total(AggregateFunction::Avg, $column, $direction);
    }

    /**
     * By the largest value of a related column, which a `TextColumn::max()` of the list shows.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    public static function max(RelatedColumn $column, SortDirection $direction = SortDirection::Descending): self
    {
        return self::total(AggregateFunction::Max, $column, $direction);
    }

    /**
     * By the smallest value of a related column, which a `TextColumn::min()` of the list shows.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    public static function min(RelatedColumn $column, SortDirection $direction = SortDirection::Descending): self
    {
        return self::total(AggregateFunction::Min, $column, $direction);
    }

    /** @param Relation<*>|RelatedColumn<*, mixed> $of */
    private static function total(AggregateFunction $function, Relation|RelatedColumn $of, SortDirection $direction): self
    {
        $total = new Aggregate($function, $of);

        return new self($total, $direction, $total->name());
    }

    /** @internal */
    public function level(): SortLevel
    {
        return new SortLevel($this->direction === SortDirection::Descending, $this->name);
    }
}
