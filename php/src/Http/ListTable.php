<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Sort;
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
     * @param  list<Sort>  $defaultSort
     */
    public function __construct(
        public Table $declared,
        public array $columns,
        public array $filters,
        public array $tabs,
        public array $searched,
        public ?array $searchLabels,
        private array $defaultSort,
    ) {}

    /** @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate> None for a name that the list doesn't sort by. */
    public function sortOf(string $name): array
    {
        return array_find($this->columns, fn (Column $column): bool => $column->isSortable && $column->name() === $name)?->sortColumns()
            ?? array_values(array_filter(array_map(fn (Sort $level) => $level->column, $this->defaultSort), fn (ModelColumn $column): bool => $column->name() === $name));
    }

    /** @return list<SortLevel> */
    public function defaultSort(): array
    {
        return array_map(fn (Sort $level): SortLevel => $level->level(), $this->defaultSort);
    }

    /** The tab of a name, or else the one that the list opens on. */
    public function tab(?string $name): ?Tab
    {
        $named = fn (?string $name): ?Tab => array_find($this->tabs, fn (Tab $tab): bool => $tab->name === $name);

        return $named($name) ?? $named($this->declared->defaultTab) ?? $this->tabs[0] ?? null;
    }

    /**
     * The table with only these columns, whose search and filters still know what the others withhold.
     *
     * @param  list<string>  $names
     */
    public function only(array $names): self
    {
        $columns = array_map(fn (string $name): ?Column => array_find($this->columns, fn (Column $column): bool => $column->name() === $name), $names);

        return new self($this->declared, array_values(array_filter($columns)), $this->filters, $this->tabs, $this->searched, $this->searchLabels, $this->defaultSort);
    }

    /** @param list<Column> $columns The same columns, with what only the schema knows. */
    public function withColumns(array $columns): self
    {
        return new self($this->declared, $columns, $this->filters, $this->tabs, $this->searched, $this->searchLabels, $this->defaultSort);
    }

    /** The table on numbered pages, whichever way the resource's own list pages. */
    public function numbered(): self
    {
        return new self($this->declared->numbered(), $this->columns, $this->filters, $this->tabs, $this->searched, $this->searchLabels, $this->defaultSort);
    }
}
