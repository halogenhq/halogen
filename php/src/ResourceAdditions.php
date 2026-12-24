<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Table\Column;
use Halogen\Table\Filter;

/** What `Panel::resourcesUsing()` adds to one resource. Each comes after the resource's own, whose policy decides on it. */
final class ResourceAdditions
{
    /**
     * @internal
     *
     * @var list<Column>
     */
    public private(set) array $columns = [];

    /**
     * @internal
     *
     * @var list<Filter>
     */
    public private(set) array $filters = [];

    /**
     * @internal
     *
     * @var list<Item|class-string<HasDefinition<*, *>>>
     */
    public private(set) array $headerActions = [];

    /**
     * @internal
     *
     * @var list<Item|class-string<HasDefinition<*, *>>>
     */
    public private(set) array $recordActions = [];

    /**
     * @internal
     *
     * @var list<Item|class-string<HasDefinition<*, *>>>
     */
    public private(set) array $recordHeaderActions = [];

    /**
     * @internal
     *
     * @var list<Item|class-string<HasDefinition<*, *>>>
     */
    public private(set) array $bulkActions = [];

    /** @param list<Column> $columns To the resource's list and its lenses'. */
    public function addColumns(array $columns): self
    {
        $this->columns = [...$this->columns, ...$columns];

        return $this;
    }

    /** @param list<Filter> $filters To the resource's list and its lenses'. */
    public function addFilters(array $filters): self
    {
        $this->filters = [...$this->filters, ...$filters];

        return $this;
    }

    /** @param list<Item|class-string<HasDefinition<*, *>>> $actions To the header of the resource's list and its lenses'. */
    public function addHeaderActions(array $actions): self
    {
        $this->headerActions = [...$this->headerActions, ...$actions];

        return $this;
    }

    /** @param list<Item|class-string<HasDefinition<*, *>>> $actions To each row. */
    public function addRecordActions(array $actions): self
    {
        $this->recordActions = [...$this->recordActions, ...$actions];

        return $this;
    }

    /** @param list<Item|class-string<HasDefinition<*, *>>> $actions To the header of a record's edit and View pages. */
    public function addRecordHeaderActions(array $actions): self
    {
        $this->recordHeaderActions = [...$this->recordHeaderActions, ...$actions];

        return $this;
    }

    /** @param list<Item|class-string<HasDefinition<*, *>>> $actions To the toolbar, for the selected records. */
    public function addBulkActions(array $actions): self
    {
        $this->bulkActions = [...$this->bulkActions, ...$actions];

        return $this;
    }
}
