<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Illuminate\Database\Eloquent\Model;

/**
 * Rows for a page's table that no query reads, such as those of another service. Each is an instance of a model that says
 * their key and casts, and needs no table of the database. The container makes the source for each request.
 *
 * @template TRow of Model
 */
abstract class TableSource
{
    /** @var class-string<TRow> */
    protected string $model;

    /**
     * The page's ability opens the table, whose rows have no actions.
     *
     * @param  Columns<TRow>  $columns
     */
    abstract public function table(Columns $columns): Table;

    /**
     * Reads the rows in the order asked, each with a key of its own that stays the same. No policy is asked of them, so leave
     * out those that the user may not see.
     *
     * @return SourcePage<TRow>
     */
    abstract public function records(SourceQuery $query): SourcePage;

    /**
     * What the source sorts by. A table with pages needs the key, which ends every order.
     *
     * @param  Columns<TRow>  $columns
     * @return list<ModelColumn<TRow, mixed>>
     */
    public function sortable(Columns $columns): array
    {
        return [];
    }

    public function isSearchable(): bool
    {
        return false;
    }

    /** @return list<string> The names of the filters that the source applies. */
    public function filterable(): array
    {
        return [];
    }

    /** @return class-string<TRow> */
    final public function model(): string
    {
        return $this->model;
    }

    final public function resolveTable(): Table
    {
        return $this->table(new Columns($this->model));
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    final public function sorts(): array
    {
        return array_map(fn (ModelColumn $column): string => $column->name(), $this->sortable(new Columns($this->model)));
    }
}
