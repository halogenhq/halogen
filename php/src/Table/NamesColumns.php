<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns that a list searches and sorts a computed one by.
 *
 * @internal
 */
trait NamesColumns
{
    /**
     * Sorts a computed column by the columns, in turn.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function sortableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->sortedBy = array_values($columns);
        $this->isSortable = true;

        return $this;
    }

    /**
     * Searches a computed column through the columns.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function searchableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->searchedBy = array_values($columns);
        $this->isSearchable = true;

        return $this;
    }

    /** The list's search looks in the column. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Gives the column a search of its own under its header, beside the list's. */
    public function searchableIndividually(): self
    {
        $this->isSearchable = $this->isSearchedAlone = true;

        return $this;
    }

    /** Searches the text as it is, which tells upper and lower case and accents apart, as for codes. */
    public function withoutSearchFolding(): self
    {
        $this->isExact = true;

        return $this;
    }

    /** Leaves the column to its own search. */
    public function withoutListSearch(): self
    {
        $this->isInListSearch = false;

        return $this;
    }
}
