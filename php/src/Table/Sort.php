<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\SortLevel;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** A level of a list's default sort. */
final readonly class Sort
{
    /** @param ModelColumn<Model, mixed>|null $column */
    private function __construct(
        /** @internal */
        public ?ModelColumn $column,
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

    /** @internal */
    public function level(): SortLevel
    {
        return new SortLevel($this->direction === SortDirection::Descending, $this->name);
    }
}
