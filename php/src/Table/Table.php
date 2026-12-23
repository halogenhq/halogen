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
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\Width;
use Halogen\Support\Responsive;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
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

    /** @var list<Sort> */
    public private(set) array $defaultSort = [];

    /**
     * What the list's search looks in besides its searchable columns.
     *
     * @internal
     *
     * @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public private(set) array $searchable = [];

    /** @internal */
    public private(set) bool $splitsSearch = true;

    /** @var list<Tab> */
    public private(set) array $tabs = [];

    /** @internal */
    public private(set) ?string $defaultTab = null;

    /** @internal */
    public private(set) FiltersLayout $filtersLayout = FiltersLayout::Dropdown;

    /**
     * @internal
     *
     * @var Map<int>|null
     */
    public private(set) ?Map $filtersFormColumns = null;

    /** @internal */
    public private(set) ?Width $filtersFormWidth = null;

    /** @internal */
    public private(set) ?RecordActionsPosition $recordActionsPosition = null;

    /** @internal */
    public private(set) Pagination $pagination = Pagination::Numbered;

    /**
     * @internal
     *
     * @var list<int>
     */
    public private(set) array $pageSizes = [10, 25, 50, 100];

    private ?int $defaultPageSize = null;

    /** @internal */
    public private(set) int $maxSelectableRecords = 1000;

    /** @internal */
    public private(set) bool $selectsCurrentPageOnly = false;

    /** @internal */
    public private(set) ?int $pollingSeconds = null;

    /** @internal */
    public private(set) bool $pausesPolling = false;

    /** @internal */
    public private(set) bool $refreshesAlone = false;

    /**
     * The application's events, each with its channel.
     *
     * @internal
     *
     * @var list<array{class-string<ShouldBroadcast>, string}>
     */
    public private(set) array $liveEvents = [];

    /** @internal */
    public private(set) ?string $emptyStateHeading = null;

    /** @internal */
    public private(set) ?string $searchPlaceholder = null;

    /** @internal */
    public private(set) ?string $emptyStateDescription = null;

    /**
     * @internal
     *
     * @var list<class-string<HasDefinition<*, *>>>
     */
    public private(set) array $emptyStateActions = [];

    /** @internal */
    public private(set) Icon|CustomIcon|null $emptyStateIcon = null;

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
        return $this->defaultSortBy([$direction === SortDirection::Descending ? Sort::descending($column) : Sort::ascending($column)]);
    }

    /**
     * Sorts the list by several columns, the next of which orders the records that those before it order alike.
     *
     * @param  list<Sort>  $levels
     */
    public function defaultSortBy(array $levels): self
    {
        $this->defaultSort = $levels;

        return $this;
    }

    /**
     * Looks for the list's search in these columns too, whether the list shows them or not.
     *
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     */
    public function searchable(array $columns): self
    {
        $this->searchable = $columns;

        return $this;
    }

    /** Looks for the whole search in one column, rather than for each of its words in any. */
    public function withoutSplitSearchTerms(): self
    {
        $this->splitsSearch = false;

        return $this;
    }

    /** @param list<Tab> $tabs The list opens on the first, unless `defaultTab()` names another. */
    public function tabs(array $tabs): self
    {
        $this->tabs = $tabs;

        return $this;
    }

    public function defaultTab(string $name): self
    {
        $this->defaultTab = $name;

        return $this;
    }

    /** Where the filters show, in place of a dropdown. */
    public function filtersLayout(FiltersLayout $layout): self
    {
        $this->filtersLayout = $layout;

        return $this;
    }

    /** @param int|array<string, int> $columns By the size of the filters' container, as in `['default' => 1, 'md' => 2]`. */
    public function filtersFormColumns(int|array $columns): self
    {
        $this->filtersFormColumns = Responsive::counts($columns);

        return $this;
    }

    /** The width of the filters' dropdown or modal. */
    public function filtersFormWidth(Width $width): self
    {
        $this->filtersFormWidth = $width;

        return $this;
    }

    public function recordActionsPosition(RecordActionsPosition $position): self
    {
        $this->recordActionsPosition = $position;

        return $this;
    }

    /** @param list<int> $sizes The page sizes that the user chooses from, the first of which is the default. */
    public function paginated(array $sizes): self
    {
        $this->pageSizes = array_values(array_unique($sizes));

        return $this;
    }

    public function defaultPaginationPageOption(int $size): self
    {
        $this->defaultPageSize = $size;

        return $this;
    }

    /** Pages without counting the records, which a large table reads faster. */
    public function simplePaginate(): self
    {
        $this->pagination = Pagination::Simple;

        return $this;
    }

    /** @internal */
    public function numbered(): self
    {
        $table = clone $this;
        $table->pagination = Pagination::Numbered;

        return $table;
    }

    /** @internal The table with nothing that changes a record. */
    public function readOnly(): self
    {
        $table = clone $this;
        $table->recordActions = self::views($this->recordActions);
        $table->toolbarActions = [];

        return $table;
    }

    /**
     * @param  array<Item|class-string<HasDefinition<*, *>>>  $items
     * @return list<Item>
     */
    private static function views(array $items): array
    {
        return array_merge([], ...array_values(array_map(fn (Item|string $item): array => match (true) {
            $item instanceof ActionGroup => self::views($item->items),
            $item instanceof ViewAction => [$item],
            default => [],
        }, $items)));
    }

    /** Pages by cursor, which reads a late page as fast as the first. It sorts by columns that hold no null alone. */
    public function cursorPaginate(): self
    {
        $this->pagination = Pagination::Cursor;

        return $this;
    }

    /** The most records that a bulk action runs on, and that a page shows. */
    public function maxSelectableRecords(int $records): self
    {
        $this->maxSelectableRecords = $records;

        return $this;
    }

    /** Leaves out the offer to select every matching record. */
    public function selectCurrentPageOnly(): self
    {
        $this->selectsCurrentPageOnly = true;

        return $this;
    }

    /** Reads the records again every so many seconds. */
    public function poll(int $seconds): self
    {
        $this->pollingSeconds = $seconds;

        return $this;
    }

    /** Lets the user pause and resume `poll()`. */
    public function pollingToggle(): self
    {
        $this->pausesPolling = true;

        return $this;
    }

    /** Shows a change of the records at once, on a panel with `broadcasting()`, rather than behind a button. */
    public function autoRefresh(): self
    {
        $this->refreshesAlone = true;

        return $this;
    }

    /**
     * Follows an event of the application's too, as a change of the records that the panel didn't make.
     *
     * Everybody who may list the records may listen, so the event says which record it is about and nothing more.
     *
     * @param  class-string<ShouldBroadcast>  $event
     * @param  string  $channel  The private one that it is sent on. In a panel with tenants it holds `{tenant}`, for the tenant's part of the URL.
     */
    public function liveOnChannel(string $event, string $channel): self
    {
        $this->liveEvents[] = [$event, $channel];

        return $this;
    }

    /** What the search box says before the user types. */
    public function searchPlaceholder(string $placeholder): self
    {
        $this->searchPlaceholder = $placeholder;

        return $this;
    }

    public function emptyStateHeading(string $heading): self
    {
        $this->emptyStateHeading = $heading;

        return $this;
    }

    public function emptyStateDescription(string $description): self
    {
        $this->emptyStateDescription = $description;

        return $this;
    }

    /**
     * Offers actions of `indexHeaderActions()` in an empty list too, or none.
     *
     * @param  class-string<HasDefinition<*, *>>  ...$actions
     */
    public function emptyStateActions(string ...$actions): self
    {
        $this->emptyStateActions = array_values($actions);

        return $this;
    }

    public function emptyStateIcon(Icon|CustomIcon $icon): self
    {
        $this->emptyStateIcon = $icon;

        return $this;
    }

    /** @internal */
    public function defaultPageSize(): int
    {
        return $this->defaultPageSize ?? $this->pageSizes[0] ?? 0;
    }

    /**
     * What the setters contradict.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        $tabs = array_map(fn (Tab $tab): string => $tab->name, $this->tabs);
        $smallest = $this->pageSizes === [] ? 0 : min($this->pageSizes);
        $largest = $this->pageSizes === [] ? 0 : max($this->pageSizes);
        $promoted = count(array_filter($this->filters, fn (Filter $filter): bool => $filter->isPromoted));

        return array_keys(array_filter([
            'paginated() needs a size of one record at least.' => $smallest < 1,
            "a page of {$largest} records is more than the {$this->maxSelectableRecords} that a selection takes. Lower it, or raise maxSelectableRecords()." => $largest > $this->maxSelectableRecords,
            "defaultPaginationPageOption() [{$this->defaultPageSize}] is none of the page sizes." => $this->defaultPageSize !== null && ! in_array($this->defaultPageSize, $this->pageSizes, true),
            'pollingToggle() needs a poll() to pause.' => $this->pausesPolling && $this->pollingSeconds === null,
            'poll() needs a second at least.' => $this->pollingSeconds !== null && $this->pollingSeconds < 1,
            // A list has room for this many beside its search.
            "{$promoted} filters are promoted(). Keep three at most." => $promoted > 3,
            'a filter is promoted(), and filtersLayout() shows it on the page already.' => $promoted > 0 && ! in_array($this->filtersLayout, [FiltersLayout::Dropdown, FiltersLayout::Modal], true),
            'two tabs have one name.' => count(array_unique($tabs)) < count($tabs),
            'a tab has no name.' => in_array('', $tabs, true),
            "defaultTab() [{$this->defaultTab}] is none of the tabs." => $this->defaultTab !== null && ! in_array($this->defaultTab, $tabs, true),
        ]));
    }
}
