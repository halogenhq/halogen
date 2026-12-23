<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource's table as the user sees it. What it withholds from them can't be searched, sorted or filtered by.
 *
 * @internal
 */
final readonly class ListTable
{
    /**
     * @param  list<Column>  $columns
     * @param  list<Filter>  $filters
     * @param  ModelColumn<Model, mixed>|null  $sorted  The column of the default sort.
     */
    public function __construct(
        public array $columns,
        public array $filters,
        private ?ModelColumn $sorted,
        public ?SortLevel $defaultSort,
    ) {}

    /** @return list<Column> */
    public function searched(): array
    {
        return array_values(array_filter($this->columns, fn (Column $column): bool => $column->isSearchable));
    }

    /** @return ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|null */
    public function sortOf(string $name): ModelColumn|RelatedColumn|null
    {
        return array_find($this->columns, fn (Column $column): bool => $column->isSortable && $column->name() === $name)->column
            ?? ($this->defaultSort?->name === $name ? $this->sorted : null);
    }
}
