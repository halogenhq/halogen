<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

final class Table
{
    /** @var list<Filter> */
    public private(set) array $filters = [];

    /** @var ModelColumn<Model, mixed>|null */
    public private(set) ?ModelColumn $defaultSort = null;

    public private(set) SortDirection $defaultSortDirection = SortDirection::Ascending;

    /** @param list<Column> $columns */
    private function __construct(public readonly array $columns) {}

    /** @param list<Column> $columns */
    public static function make(array $columns): self
    {
        return new self($columns);
    }

    /** @param list<Filter> $filters */
    public function filters(array $filters): self
    {
        $this->filters = $filters;

        return $this;
    }

    /**
     * Sorts the list while its query string asks for no sort.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function defaultSort(ModelColumn $column, SortDirection $direction = SortDirection::Ascending): self
    {
        $this->defaultSort = $column;
        $this->defaultSortDirection = $direction;

        return $this;
    }
}
