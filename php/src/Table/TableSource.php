<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Columns;
use Halogen\Stores\RecordStore;
use Illuminate\Database\Eloquent\Model;

/**
 * Rows for a page's table that no query reads, such as those of another service. The page's ability opens the table, whose
 * rows have no actions, and no policy is asked of a row.
 *
 * @template TRow of Model
 *
 * @extends RecordStore<TRow>
 */
abstract class TableSource extends RecordStore
{
    /** @param Columns<TRow> $columns */
    abstract public function table(Columns $columns): Table;

    final public function resolveTable(): Table
    {
        return $this->table(new Columns($this->model));
    }
}
