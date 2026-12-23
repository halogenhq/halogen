<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;

/**
 * Where records live that no table of the database keeps, such as the files of a disk or the entries of another service.
 * Each is an instance of a model that says their key and casts, and has no table. A resource names the store in `$recordStore`.
 * What else the store does is said by the interfaces that it implements: `FindsRecords`, `CreatesRecords`,
 * `UpdatesRecords`, `DeletesRecords`, `VersionsRecords` and `ChecksExistence`. The container makes it for each request.
 *
 * @template TRecord of Model
 */
abstract class RecordStore
{
    /** @var class-string<TRecord> */
    protected string $model;

    /**
     * Reads the records in the order asked, each with a key of its own that stays the same. No scope narrows them, so leave
     * out those that the user may not see.
     *
     * @return SourcePage<TRecord>
     */
    abstract public function records(SourceQuery $query): SourcePage;

    /**
     * What the store sorts by. A table with pages needs the key, which ends every order.
     *
     * @param  Columns<TRecord>  $columns
     * @return list<ModelColumn<TRecord, mixed>>
     */
    public function sortable(Columns $columns): array
    {
        return [];
    }

    public function isSearchable(): bool
    {
        return false;
    }

    /** @return list<string> The names of the filters that the store applies. */
    public function filterable(): array
    {
        return [];
    }

    /** @return class-string<TRecord> */
    final public function model(): string
    {
        return $this->model;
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

    /**
     * @internal
     *
     * @return TRecord|null
     */
    final public function reach(string $key): ?Model
    {
        $record = $this instanceof FindsRecords ? $this->find($key) : null;

        return $record instanceof $this->model ? $record : null;
    }
}
