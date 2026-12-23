<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Action\Action;
use Halogen\Action\ActionGroup;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Column as ModelColumn;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

final class Table
{
    /** @var list<Filter> */
    public private(set) array $filters = [];

    /** @var list<Item|class-string<HasDefinition<*, *>>> */
    public private(set) array $recordActions;

    /** @var list<Item|class-string<HasDefinition<*, *>>> */
    public private(set) array $toolbarActions;

    /** @var ModelColumn<Model, mixed>|null */
    public private(set) ?ModelColumn $defaultSort = null;

    public private(set) SortDirection $defaultSortDirection = SortDirection::Ascending;

    /** @param list<Column> $columns */
    private function __construct(public readonly array $columns)
    {
        $this->recordActions = [ActionGroup::make([EditAction::make(), DeleteAction::make()])];
        $this->toolbarActions = [DeleteBulkAction::make()];
    }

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
     * The actions of each row, in place of a menu of Edit and Delete. An action that nothing places can't run.
     *
     * @param  list<Item|class-string<Action<*, *>>>  $actions
     */
    public function recordActions(array $actions): self
    {
        $this->recordActions = $actions;

        return $this;
    }

    /**
     * The actions of the selected records, in place of Delete, and those of the resource beside them.
     *
     * @param  list<Item|class-string<BulkAction<*, *>|BulkCollectionAction<*, *>|ResourceAction<*, *>>>  $actions
     */
    public function toolbarActions(array $actions): self
    {
        $this->toolbarActions = $actions;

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
