<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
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
     * @param  list<Tab>  $tabs
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $searched
     * @param  list<string>|null  $searchLabels  Where the search looks in a column that the list doesn't mark.
     * @param  ModelColumn<Model, mixed>|null  $sorted  The column of the default sort.
     */
    public function __construct(
        public Table $declared,
        public array $columns,
        public array $filters,
        public array $tabs,
        public array $searched,
        public ?array $searchLabels,
        private ?ModelColumn $sorted,
        public ?SortLevel $defaultSort,
    ) {}

    /** @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate> None for a name that the list doesn't sort by. */
    public function sortOf(string $name): array
    {
        return array_find($this->columns, fn (Column $column): bool => $column->isSortable && $column->name() === $name)?->sortColumns()
            ?? ($this->sorted !== null && $this->defaultSort?->name === $name ? [$this->sorted] : []);
    }

    /** The tab of a name, or else the one that the list opens on. */
    public function tab(?string $name): ?Tab
    {
        $named = fn (?string $name): ?Tab => array_find($this->tabs, fn (Tab $tab): bool => $tab->name === $name);

        return $named($name) ?? $named($this->declared->defaultTab) ?? $this->tabs[0] ?? null;
    }
}
