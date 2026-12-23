<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\SortLevel;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** A level of a list's default sort. */
final readonly class Sort
{
    /** @param ModelColumn<Model, mixed> $column */
    private function __construct(public ModelColumn $column, public SortDirection $direction) {}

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

    /** @internal */
    public function level(): SortLevel
    {
        return new SortLevel($this->direction === SortDirection::Descending, $this->column->name());
    }
}
