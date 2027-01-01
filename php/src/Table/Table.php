<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionGroup;
use Halogen\Action\BuiltinAction;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\ResourceAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\ResourceAdditions;
use Halogen\Schema;
use Halogen\Schema\Color;
use Halogen\Schema\ColumnLayout;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\EmptyStateComponent;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\RecordClick;
use Halogen\Schema\SearchMode;
use Halogen\Schema\TableDensity;
use Halogen\Schema\Width;
use Halogen\Support\Responsive;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use SortDirection;

final class Table
{
    private const int MOST_IN_BROWSER = 1000;

    /** @var list<Filter> */
    public private(set) array $filters = [];

    /** @var list<Item|class-string<HasDefinition<*, *>>> */
    public private(set) array $recordActions;

    /** @var list<Item|class-string<HasDefinition<*, *>>> */
    public private(set) array $toolbarActions;

    /** @var list<Sort> */
    public private(set) array $defaultSort = [] {
        get => $this->defaultSort === [] && $this->position !== null ? [Sort::ascending($this->position)] : $this->defaultSort;
    }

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
    public private(set) ?string $filtersFormMaxHeight = null;

    /** @internal */
    public private(set) ?bool $defersFilters = null;

    /**
     * @internal
     *
     * @var list<FiltersFormPart>
     */
    public private(set) array $filtersFormSchema = [];

    /** @internal */
    public private(set) ?RecordActionsPosition $recordActionsPosition = null;

    /** @internal */
    public private(set) Pagination $pagination = Pagination::Numbered {
        // Pages would leave records out of the order that the user sends, and children away from their parents.
        get => ($this->position !== null || $this->parent !== null) && ! $this->pagination->isByCursor() ? Pagination::None : $this->pagination;
    }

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

    /** @internal */
    public private(set) ?string $heading = null;

    /** @internal */
    public private(set) ?string $description = null;

    /** @internal */
    public private(set) bool $isLazyLoaded = false;

    /**
     * @internal
     *
     * @var list<Group>
     */
    public private(set) array $groups = [];

    /** @internal */
    public private(set) ?string $defaultGroup = null;

    /** @internal */
    public private(set) bool $isStriped = false;

    /** @internal */
    public private(set) bool $hasColumnBorders = false;

    /** @internal */
    public private(set) bool $isStackedOnMobile = true;

    /** @internal */
    public private(set) ?TableDensity $density = null;

    /**
     * @internal
     *
     * @var Map<int>|null
     */
    public private(set) ?Map $contentGrid = null;

    /** @internal */
    public private(set) ?RecordClick $recordClick = null;

    /** @internal */
    public private(set) ?Infolist $expansion = null;

    /** @internal */
    public private(set) bool $expandsSingle = false;

    /** @internal */
    public private(set) bool $isSelectable = false;

    /** @internal */
    public private(set) bool $keepsQuery = true;

    /** @internal */
    public private(set) bool $hasSavedViews = true;

    /** @internal */
    public private(set) bool $offersCreateAnother = true;

    /** @internal */
    public private(set) bool $isReadOnly = false;

    /** @internal */
    public private(set) ?string $readOnlyAbility = null;

    /** @internal */
    public private(set) ?Closure $recordColor = null;

    /** @internal */
    public private(set) ?Closure $recordUrl = null;

    /** @internal */
    public private(set) bool $isClientSide = false;

    /** @internal */
    public private(set) ?int $countLimit = null;

    /** @internal */
    public private(set) SearchMode $searchMode = SearchMode::Contains;

    /** @internal */
    public private(set) ?string $searchLanguage = null;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $searchVector = null;

    /** @internal */
    public private(set) ?Closure $searchEngine = null;

    /** @internal */
    public private(set) ?Closure $searchedUsing = null;

    /** @internal */
    public private(set) ?int $searchDebounce = null;

    /** @internal */
    public private(set) bool $searchesOnBlur = false;

    /** @internal */
    public private(set) bool $offersAllRecords = false;

    /** @internal */
    public private(set) bool $hasExtremeLinks = false;

    /** @internal */
    public private(set) ?EmptyStateComponent $emptyState = null;

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $emptyStateProps = [];

    /**
     * @internal
     *
     * @var list<Column>
     */
    public private(set) array $columns;

    /** @internal */
    public private(set) ?Board $board = null;

    /** @internal */
    public private(set) ?Calendar $calendar = null;

    /** @internal */
    public private(set) ?Planner $planner = null;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $position = null;

    /**
     * @internal
     *
     * @var Relation<*>|null
     */
    public private(set) ?Relation $parent = null;

    private ?int $maxDepth = null;

    private bool $hasOwnRecordActions = false;

    private bool $hasOwnToolbarActions = false;

    /** @param list<Laid> $laid */
    private function __construct(private array $laid)
    {
        $this->columns = self::columnsOf($laid);
        $this->recordActions = [ActionGroup::make([EditAction::make(), DeleteAction::make()])];
        $this->toolbarActions = [DeleteBulkAction::make()];
    }

    /** @param list<Column|ColumnGroup|CardLayout> $columns With a `Split`, a `Stack`, a `Panel` or a `contentGrid()`, the list shows each record as a card. */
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
        [$this->recordActions, $this->hasOwnRecordActions] = [$actions, true];

        return $this;
    }

    /**
     * The actions of the selected records, in place of Delete, and those of the resource beside them.
     *
     * @param  list<Item|class-string<BulkAction<*, *>|BulkCollectionAction<*, *>|ResourceAction<*, *>>>  $actions
     */
    public function toolbarActions(array $actions): self
    {
        [$this->toolbarActions, $this->hasOwnToolbarActions] = [$actions, true];

        return $this;
    }

    /**
     * What the user may group the records by.
     *
     * @param  list<Group>  $groups
     */
    public function groups(array $groups): self
    {
        $this->groups = $groups;

        return $this;
    }

    /**
     * The group that the list opens on, one of `groups()`, until the user chooses another or none.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    public function defaultGroup(ModelColumn|RelatedColumn $column): self
    {
        $this->defaultGroup = $column instanceof RelatedColumn ? "{$column->relation()}__{$column->name()}" : $column->name();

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

    /**
     * How the search finds its words in the searchable text columns. Each needs the indexes of a migration:
     *
     * - `Trigram` finds what `Contains` does. On PostgreSQL it reads a `gin_trgm_ops` index of `immutable_unaccent(column)`.
     * - `FullText` finds a word by its start, and a quoted phrase by whole words, by one full-text index over all those
     *   columns, in their order, and sorts by relevance while the user sorts by nothing. On SQLite, which Laravel has no
     *   full-text search for, it finds what `Contains` does.
     *
     * A user from whom the table withholds one of the columns searches the others as `Contains` does.
     */
    public function searchMode(SearchMode $mode): self
    {
        $this->searchMode = $mode;

        return $this;
    }

    /** PostgreSQL's text search configuration that the full-text index has, which is `english` unless set. */
    public function searchLanguage(string $configuration): self
    {
        $this->searchLanguage = $configuration;

        return $this;
    }

    /**
     * Reads PostgreSQL's full-text search from a stored `tsvector` of the searchable columns.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function searchVector(ModelColumn $column): self
    {
        $this->searchVector = $column;

        return $this;
    }

    /**
     * Finds the records whose keys a search engine gives, as `Post::search($search)->take($limit)->keys()` does with Scout.
     * The list still keeps to those that the user reaches. The engine indexes no more than the searchable columns.
     *
     * @param  Closure(string, int): iterable<int|string>  $keys
     */
    public function searchEngine(Closure $keys): self
    {
        $this->searchEngine = $keys;
        $this->searchMode = SearchMode::Engine;

        return $this;
    }

    /**
     * Searches with conditions of the host's own, in a group beside the list's others. A user from whom the table withholds a
     * searchable column searches the others by the text that they contain.
     *
     * @template TModel of Model
     * @template TUser of Authenticatable
     *
     * @param  Closure(Builder<TModel>, string, TUser): mixed  $search
     */
    public function searchUsing(Closure $search): self
    {
        $this->searchedUsing = $search;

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
        $this->filtersFormColumns = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    /** The width of the filters' dropdown or modal. */
    public function filtersFormWidth(Width $width): self
    {
        $this->filtersFormWidth = $width;

        return $this;
    }

    /** The height past which the filters' dropdown or modal scrolls, as in `24rem`. */
    public function filtersFormMaxHeight(string $height): self
    {
        $this->filtersFormMaxHeight = $height;

        return $this;
    }

    /**
     * Lays the filters out in grids and sections. Those that no part names follow.
     *
     * @param  list<FiltersFormPart>  $parts
     */
    public function filtersFormSchema(array $parts): self
    {
        $this->filtersFormSchema = $parts;

        return $this;
    }

    /** Filters the list once the user applies their changes, beside the list too. A dropdown and a modal always do. */
    public function deferFilters(): self
    {
        $this->defersFilters = true;

        return $this;
    }

    /** Filters the list as the user changes each filter. */
    public function withoutDeferredFilters(): self
    {
        $this->defersFilters = false;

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

    /** The page size that the table starts with, which joins the sizes to choose from. */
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
        $table->defaultSort = $this->defaultSort;
        $table->position = $table->parent = null;
        $table->pagination = Pagination::Numbered;

        return $table;
    }

    /** @internal The rows alone, for a page that asks the server nothing more. */
    public function still(): self
    {
        $table = clone $this;
        $table->pagination = Pagination::None;
        $table->pollingSeconds = null;
        $table->defaultGroup = null;
        $table->filtersFormSchema = [];
        $table->pausesPolling = $table->isSelectable = $table->isClientSide = $table->isLazyLoaded = false;
        $table->emptyState = null;
        $table->recordClick = null;

        return $table;
    }

    /** @internal The table without the actions of its own that the resource has no use for. Those that the host gave stay. */
    public function defaultingTo(bool $edits, bool $deletes): self
    {
        if ($edits && $deletes) {
            return $this;
        }
        $table = clone $this;
        $menu = [...($edits ? [EditAction::make()] : []), ...($deletes ? [DeleteAction::make()] : [])];
        if (! $this->hasOwnRecordActions) {
            $table->recordActions = $menu === [] ? [] : [ActionGroup::make($menu)];
        }
        if (! $this->hasOwnToolbarActions) {
            $table->toolbarActions = $deletes ? [DeleteBulkAction::make()] : [];
        }

        return $table;
    }

    /** @internal The table with what the panel adds to several resources. */
    public function adding(ResourceAdditions $additions): self
    {
        $table = clone $this;
        $table->laid = [...$this->laid, ...$additions->columns];
        $table->columns = self::columnsOf($table->laid);
        $table->filters = [...$this->filters, ...$additions->filters];
        $table->recordActions = [...$this->recordActions, ...$additions->recordActions];
        $table->toolbarActions = [...$this->toolbarActions, ...$additions->bulkActions];

        return $table;
    }

    /**
     * @param  list<Laid>  $laid
     * @return list<Column>
     */
    private static function columnsOf(array $laid): array
    {
        return array_merge([], ...array_map(fn (Laid $part): array => $part->columns(), $laid));
    }

    /** @internal The table with nothing that changes a record. */
    public function readOnly(): self
    {
        $table = clone $this;
        $table->recordActions = self::views($this->recordActions);
        $table->toolbarActions = $table->emptyStateActions = [];
        $table->hasOwnRecordActions = $table->hasOwnToolbarActions = true;
        $table->isReadOnly = true;

        return $table;
    }

    /** @internal The table without the built-in actions that write, as a relation manager has it on its owner's View page. */
    public function withoutBuiltinWrites(): self
    {
        $table = clone $this;
        $table->recordActions = ActionGroup::filter($this->recordActions, BuiltinAction::isOnReadOnly(...));
        $table->toolbarActions = ActionGroup::filter($this->toolbarActions, BuiltinAction::isOnReadOnly(...));
        $table->hasOwnRecordActions = $table->hasOwnToolbarActions = true;

        return $table;
    }

    /** @internal The table with nothing that runs, that is kept for a user, or that offers the records of a relation. */
    public function forGuests(): self
    {
        $table = $this->readOnly();
        [$table->recordActions, $table->hasSavedViews] = [[], false];
        $table->filters = array_values(array_filter($this->filters, fn (Filter $filter): bool => ! $filter instanceof SelectFilter || $filter->offeredRecords() === null));

        return $table;
    }

    /** @internal A nested resource's table on a page of its parent, which leaves the trash, the layouts and the order to the resource's own list. */
    public function amongManagers(): self
    {
        $table = clone $this;
        $table->filters = array_values(array_filter($this->filters, fn (Filter $filter): bool => ! $filter instanceof TrashedFilter));
        [$table->board, $table->calendar, $table->planner, $table->position, $table->parent, $table->maxDepth] = [null, null, null, null, null, null];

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

    /** A heading over the table, inside its page. */
    public function heading(string $heading): self
    {
        $this->heading = $heading;

        return $this;
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    public function striped(): self
    {
        $this->isStriped = true;

        return $this;
    }

    public function columnBorders(): self
    {
        $this->hasColumnBorders = true;

        return $this;
    }

    /** Keeps the rows as rows on a phone, where they scroll sideways, rather than as cards. */
    public function withoutStackedOnMobile(): self
    {
        $this->isStackedOnMobile = false;

        return $this;
    }

    /** How dense the rows are until the user chooses. */
    public function density(TableDensity $density): self
    {
        $this->density = $density;

        return $this;
    }

    /**
     * Shows each record as a card, this many of them side by side.
     *
     * @param  int|array<string, int>  $columns  By the size of the list, as in `['default' => 1, 'md' => 2]`.
     */
    public function contentGrid(int|array $columns): self
    {
        $this->contentGrid = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    /** What a click on a row does, in place of opening the record. */
    public function recordClick(RecordClick $click): self
    {
        $this->recordClick = $click;

        return $this;
    }

    /** Opens each row on what the infolist shows of its record, which loads as the row opens. */
    public function expand(Infolist $infolist): self
    {
        $this->expansion = $infolist;

        return $this;
    }

    /** Closes the open row as another opens. */
    public function expandSingle(): self
    {
        $this->expandsSingle = true;

        return $this;
    }

    /** Lets the user see the records as cards on a board too, `?layout=board`. */
    public function board(Board $board): self
    {
        $this->board = $board;

        return $this;
    }

    /** Lets the user see the records on a calendar too, `?layout=calendar`. */
    public function calendar(Calendar $calendar): self
    {
        $this->calendar = $calendar;

        return $this;
    }

    /** Lets the user see the records in a row for each related record too, `?layout=planner`. */
    public function planner(Planner $planner): self
    {
        $this->planner = $planner;

        return $this;
    }

    /**
     * Lets a user whom the policy's `reorder` allows put the records in order, which the column keeps from one on. The table
     * sorts by the column, on one page. With tree(), each record has its position among those under the same parent.
     *
     * @param  ModelColumn<Model, int>  $position
     */
    public function reorderable(ModelColumn $position): self
    {
        $this->position = $position;

        return $this;
    }

    /**
     * Shows each record under the one that the relationship names, in the table's default sort and on one page. A search, a
     * filter and another sort list the records flat.
     *
     * @param  Relation<BelongsTo<covariant Model, covariant Model>>  $parent
     */
    public function tree(Relation $parent): self
    {
        $this->parent = $parent;

        return $this;
    }

    /** The most levels that a record of the tree goes down to, counted from 1 for those without a parent. */
    public function maxDepth(int $levels): self
    {
        $this->maxDepth = $levels;

        return $this;
    }

    /** @internal */
    public function nesting(): ?Tree
    {
        return $this->parent === null ? null : Tree::of($this->parent, $this->maxDepth);
    }

    /** Reads the records after the page shows, for a table whose query is slow. An infinite scroll reads its first with the page. */
    public function lazyLoaded(): self
    {
        $this->isLazyLoaded = true;

        return $this;
    }

    /** @internal */
    public function isDeferred(): bool
    {
        return $this->isLazyLoaded && $this->pagination !== Pagination::Scroll;
    }

    /** Lets the user select rows without a bulk action, for an action of the row that reads the selection. */
    public function selectable(): self
    {
        $this->isSelectable = true;

        return $this;
    }

    /** Forgets the list's search, filters, sort and page once the user leaves it. */
    public function withoutQueryPersistence(): self
    {
        $this->keepsQuery = false;

        return $this;
    }

    public function withoutSavedViews(): self
    {
        $this->hasSavedViews = false;

        return $this;
    }

    /** Leaves "Create and add another" out of the create page. */
    public function withoutCreateAnother(): self
    {
        $this->offersCreateAnother = false;

        return $this;
    }

    /** Leaves everything that changes a record out for a user with the policy's ability, and refuses it. */
    public function readOnlyFor(string $ability): self
    {
        $this->readOnlyAbility = $ability;

        return $this;
    }

    /**
     * The color of each row, or null for none.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Color|CustomColor|null)  $color
     */
    public function recordColorUsing(Closure $color): self
    {
        $this->recordColor = $color;

        return $this;
    }

    /**
     * Where a click on each row leads, or null for nowhere. The URL's scheme is one of http, https, mailto and tel.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $url
     */
    public function recordUrlUsing(Closure $url): self
    {
        $this->recordUrl = $url;

        return $this;
    }

    /** Leaves the rows without a link. Their actions still lead to the record's pages. */
    public function withoutRecordUrl(): self
    {
        $this->recordUrl = static fn (): null => null;

        return $this;
    }

    /** Searches once the user has stopped typing for so long, which is 500 without it. */
    public function searchDebounce(int $milliseconds): self
    {
        $this->searchDebounce = $milliseconds;

        return $this;
    }

    /** Searches once the user leaves the input or presses Enter, rather than as they type. */
    public function searchOnBlur(): self
    {
        $this->searchesOnBlur = true;

        return $this;
    }

    /** Offers a page of as many records as a selection takes. */
    public function allPaginationPageOption(): self
    {
        $this->offersAllRecords = true;

        return $this;
    }

    /** Links to the first and the last page, and takes a page that the user types. */
    public function extremePaginationLinks(): self
    {
        $this->hasExtremeLinks = true;

        return $this;
    }

    /** Loads the next records as the end of the list scrolls into view. */
    public function infiniteScroll(): self
    {
        $this->pagination = Pagination::Scroll;

        return $this;
    }

    /** Sends every record at once, up to `maxSelectableRecords()`, for the browser to sort, search and sum up. */
    public function clientSide(): self
    {
        $this->isClientSide = true;

        return $this->withoutPagination();
    }

    /** Counts no more records than this, for a table where a count is slow. Past it the total reads as this many and more. */
    public function countLimit(int $records): self
    {
        $this->countLimit = $records;

        return $this;
    }

    /** Shows the records on one page, of up to `maxSelectableRecords()`. */
    public function withoutPagination(): self
    {
        $this->pagination = Pagination::None;

        return $this;
    }

    /**
     * Shows a component of the host's own in an empty list.
     *
     * @param  array<string, mixed>  $props
     */
    public function emptyState(string $component, array $props = []): self
    {
        $this->emptyState = new EmptyStateComponent($component, new Map($props));
        $this->emptyStateProps = $props;

        return $this;
    }

    /**
     * What needs a query, where a source gives the table its rows.
     *
     * @internal
     *
     * @return list<string>
     */
    public function sourceProblems(bool $isOfStore = false): array
    {
        return array_keys(array_filter([
            'a source gives numbered pages. Drop the pages by cursor.' => $this->pagination->isByCursor(),
            'a source counts its rows itself. Drop countLimit().' => $this->countLimit !== null,
            'tabs() narrow a query, which a source has none of. Use a filter.' => $this->tabs !== [],
            'groups() order a query, which a source has none of.' => $this->groups !== [],
            'board(), calendar() and planner() narrow a query, which a source has none of.' => $this->board !== null || $this->calendar !== null || $this->planner !== null,
            'reorderable() writes the positions, which a source has none of.' => $this->position !== null,
            'tree() reads a relation, which a row of a source has none of.' => $this->parent !== null,
            'expand() reads one record, which a page has no URL for.' => ! $isOfStore && $this->expansion !== null,
            'a source searches on its own. Drop searchMode(), searchEngine() and searchUsing().' => $this->searchMode !== SearchMode::Contains || $this->searchedUsing !== null,
            'a column searches on its own, and a source gets one search alone. Drop searchableIndividually().' => array_any($this->columns, fn (Column $column): bool => $column->isSearchedAlone),
            'a column writes its cells, and a source\'s rows can\'t change.' => ! $isOfStore && array_any($this->columns, fn (Column $column): bool => $column instanceof EditableColumn),
            'a column reads a relation, which a row of a source has none of. Put the value on the row.' => array_any($this->columns, fn (Column $column): bool => $column->column instanceof RelatedColumn || $column->column instanceof Aggregate)
                || array_any($this->searchable, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof RelatedColumn),
            'an image is on a private disk, and no policy says who sees a source\'s rows. Give its URL.' => ! $isOfStore && array_any($this->columns, fn (Column $column): bool => $column instanceof ImageColumn && $column->storage()?->isPublic() === false),
            'a CustomSummary is an aggregate of a query, which a source has none of.' => array_any($this->columns, fn (Column $column): bool => array_any($column->summarizers, fn (Summarizer $one): bool => $one instanceof CustomSummary)),
        ]));
    }

    /** @return array<string, bool> */
    private function clientSideProblems(): array
    {
        $shown = array_map(fn (Column $column): string => $column->name(), $this->columns);

        return ! $this->isClientSide ? [] : [
            'clientSide() sends at most 1,000 records. Lower maxSelectableRecords().' => $this->maxSelectableRecords > self::MOST_IN_BROWSER,
            'clientSide() has the browser sort the records, which groups none. Drop the groups.' => $this->groups !== [],
            'clientSide() has the browser sum up the records, which computes no summary of the host\'s own.' => array_any($this->columns, fn (Column $column): bool => array_any($column->summarizers, fn (Summarizer $one): bool => $one instanceof CustomSummary)),
            'clientSide() has the browser sort a column by the values that it shows. Drop sortableBy().' => array_any($this->columns, fn (Column $column): bool => $column->column instanceof Computed && $column->isSortable),
            'clientSide() has the browser search the values that the columns show, in which the search of a related or an unshown column finds nothing.' => array_any($this->searchable, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof RelatedColumn || ! in_array($column->name(), $shown, true))
                || array_any($this->columns, fn (Column $column): bool => $column->isSearchable && ! $column->column instanceof ModelColumn),
            'clientSide() has the browser search. Drop searchMode(), searchEngine() and searchUsing().' => $this->searchMode !== SearchMode::Contains || $this->searchedUsing !== null,
        ];
    }

    private function showsCards(): bool
    {
        return $this->contentGrid !== null || array_any($this->laid, fn (Laid $part): bool => $part instanceof CardLayout);
    }

    /**
     * How each record lays the shown columns out as a card, or null for rows.
     *
     * @internal
     *
     * @param  list<string>  $shown
     * @return list<ColumnLayout>|null
     */
    public function layout(array $shown): ?array
    {
        return $this->showsCards()
            ? array_values(array_filter(array_map(fn (Laid $part): ?ColumnLayout => $part->laid($shown), $this->laid)))
            : null;
    }

    /**
     * @internal
     *
     * @param  list<string>  $shown
     * @return list<Schema\ColumnGroup>
     */
    public function columnGroups(array $shown): array
    {
        return array_values(array_filter(array_map(fn (Laid $part): ?Schema\ColumnGroup => $part instanceof ColumnGroup ? $part->toSchema($shown) : null, $this->laid)));
    }

    /**
     * @internal
     *
     * @return list<int>
     */
    public function pageSizes(): array
    {
        $sizes = $this->offeredSizes();

        return $this->offersAllRecords ? array_values(array_unique([...array_filter($sizes, fn (int $size): bool => $size < $this->maxSelectableRecords), $this->maxSelectableRecords])) : $sizes;
    }

    /** @return list<int> */
    private function offeredSizes(): array
    {
        return $this->defaultPageSize === null ? $this->pageSizes : self::joined($this->pageSizes, $this->defaultPageSize);
    }

    /**
     * @param  list<int>  $sizes
     * @return list<int> The sizes with this one among them, before the first that is larger.
     */
    private static function joined(array $sizes, int $size): array
    {
        if (in_array($size, $sizes, true)) {
            return $sizes;
        }
        $before = array_find_key($sizes, fn (int $offered): bool => $offered > $size) ?? count($sizes);

        return [...array_slice($sizes, 0, $before), $size, ...array_slice($sizes, $before)];
    }

    /** @internal The table with a page size of its widget among its own. */
    public function offering(int $size): self
    {
        $table = clone $this;
        $table->pageSizes = self::joined($this->pageSizes, $size);

        return $table;
    }

    /** @internal How many records a page holds, where the query string asks for a size that the table may not offer. */
    public function perPage(?int $asked): int
    {
        return match (true) {
            $this->pagination === Pagination::None => $this->maxSelectableRecords,
            $asked !== null && in_array($asked, $this->pageSizes(), true) => $asked,
            default => $this->defaultPageSize(),
        };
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
        $sizes = $this->offeredSizes() ?: [0];
        [$smallest, $largest] = [min($sizes), max($sizes)];
        $groups = array_map(fn (Group $group): string => $group->name(), $this->groups);
        $laidOut = array_merge([], ...array_map(fn (FiltersFormPart $part): array => $part->names(), $this->filtersFormSchema));
        $unknown = array_diff($laidOut, array_map(fn (Filter $filter): string => $filter->name, $this->filters));

        return array_keys(array_filter([
            'paginated() needs a size of one record at least.' => $smallest < 1,
            "a page of {$largest} records is more than the {$this->maxSelectableRecords} that a selection takes. Lower it, or raise maxSelectableRecords()." => $largest > $this->maxSelectableRecords,
            'a column has a heading of a ColumnGroup, and a card has none. Keep the group, or the cards.' => $this->showsCards() && array_any($this->laid, fn (Laid $part): bool => $part instanceof ColumnGroup),
            'expandSingle() and a click that expands need what a row opens on: call expand().' => $this->expansion === null && ($this->expandsSingle || $this->recordClick === RecordClick::Expand),
            'expand() takes entries that no fields are among.' => $this->expansion?->hasFields() ?? false,
            'searchDebounce() is under zero.' => $this->searchDebounce !== null && $this->searchDebounce < 0,
            'allPaginationPageOption() needs pages to choose.' => $this->offersAllRecords && $this->pagination === Pagination::None,
            'extremePaginationLinks() needs numbered pages.' => $this->hasExtremeLinks && $this->pagination !== Pagination::Numbered,
            'emptyState() takes the place of the heading, the description, the icon and the actions of the empty list.' => $this->emptyState !== null
                && ($this->emptyStateHeading !== null || $this->emptyStateDescription !== null || $this->emptyStateIcon !== null || $this->emptyStateActions !== []),
            'poll() needs a second at least.' => $this->pollingSeconds !== null && $this->pollingSeconds < 1,
            "filtersFormMaxHeight() [{$this->filtersFormMaxHeight}] is no height such as 24rem or 60vh." => $this->filtersFormMaxHeight !== null && preg_match('/^(?=.*[1-9])\d+(\.\d+)?(px|rem|em|vh|dvh|svh)$/D', $this->filtersFormMaxHeight) !== 1,
            'filtersFormSchema() lays a filter out twice.' => count(array_unique($laidOut)) < count($laidOut),
            'filtersFormSchema() names '.implode(' and ', $unknown).', which no filter is.' => $unknown !== [],
            'board() loads more of each column on its own, and calendar() and planner() every record of their days. Drop them, or the pages by cursor.' => ($this->board !== null || $this->calendar !== null || $this->planner !== null) && $this->pagination->isByCursor(),
            'calendar() and planner() start a record at one column and end it at two. A move writes one end, so give both the same.' => $this->hasTwoEnds(),
            'reorderable() lists the records by its column alone. Drop defaultSort(), or sort by that column.' => $this->position !== null && array_map(fn (Sort $level): ?string => $level->column?->name(), $this->defaultSort) !== [$this->position->name()],
            'reorderable() shows every record on one page. Drop the pages by cursor.' => $this->position !== null && $this->pagination !== Pagination::None,
            'reorderable() orders the whole list, and only() keeps some of it off the board. Drop only().' => $this->position !== null && ($this->board->leavesOut ?? false),
            'reorderable() orders the whole list, and a group has an order of its own. Drop the groups.' => $this->position !== null && $this->groups !== [],
            "maxDepth() [{$this->maxDepth}] leaves no level." => $this->maxDepth !== null && $this->maxDepth < 1,
            "tree() needs a BelongsTo of the model to itself, which [{$this->parent?->name()}] isn't." => $this->parent !== null && $this->nesting() === null,
            'tree() shows every record on one page. Drop the pages by cursor.' => $this->parent !== null && $this->pagination !== Pagination::None,
            'tree() shows every record under its parent, and a tab shows some of them. Drop the tabs.' => $this->parent !== null && $this->tabs !== [],
            'tree() puts each record under its parent, and a group under its own heading. Drop the groups.' => $this->parent !== null && $this->groups !== [],
            'tree() nests rows, and a card has none. Drop the layout of cards.' => $this->parent !== null && $this->showsCards(),
            'tree() opens what stands under a row, and expand() the row itself. Drop one.' => $this->parent !== null && $this->expansion !== null,
            'reorderable() puts the records of a tree in order under each parent, and board() in one order of its own. Drop one.' => $this->parent !== null && $this->position !== null && $this->board !== null,
            'countLimit() counts one record at least.' => $this->countLimit !== null && $this->countLimit < 1,
            'searchMode(SearchMode::Engine) needs the keys that the engine finds: call searchEngine().' => $this->searchMode === SearchMode::Engine && $this->searchEngine === null,
            'searchEngine() and searchMode() say two ways to search. Keep one.' => $this->searchMode !== SearchMode::Engine && $this->searchEngine !== null,
            'searchUsing() searches on its own. Drop searchMode() and searchEngine().' => $this->searchedUsing !== null && $this->searchMode !== SearchMode::Contains,
            'searchLanguage() and searchVector() are for searchMode(SearchMode::FullText).' => ($this->searchLanguage !== null || $this->searchVector !== null) && $this->searchMode !== SearchMode::FullText,
            "searchLanguage() [{$this->searchLanguage}] is no name of a configuration." => $this->searchLanguage !== null && preg_match('/^[a-z_][a-z0-9_]*$/D', $this->searchLanguage) !== 1,
            'a full-text search orders its records by relevance, which no cursor follows. Drop the mode, or the pages by cursor.' => $this->searchMode === SearchMode::FullText && $this->pagination->isByCursor(),
            'a search by an engine or by searchUsing() has no column to withhold: name those that it reads with searchable().' => ($this->searchEngine !== null || $this->searchedUsing !== null) && $this->searchable === [] && array_all($this->columns, fn (Column $column): bool => ! $column->isSearchable || ! $column->isInListSearch),
            ...$this->clientSideProblems(),
            'two groups are of one column.' => count(array_unique($groups)) < count($groups),
            "defaultGroup() [{$this->defaultGroup}] is none of the groups()." => $this->defaultGroup !== null && ! in_array($this->defaultGroup, $groups, true),
            'two tabs have one name.' => count(array_unique($tabs)) < count($tabs),
            'a tab has no name.' => in_array('', $tabs, true),
            "defaultTab() [{$this->defaultTab}] is none of the tabs." => $this->defaultTab !== null && ! in_array($this->defaultTab, $tabs, true),
        ]));
    }

    private function hasTwoEnds(): bool
    {
        [$calendar, $planner] = [$this->calendar?->span, $this->planner?->span];

        return $calendar !== null && $planner !== null && $calendar->moves && $planner->moves && $calendar->end !== null && $planner->end !== null
            && $calendar->start->name() === $planner->start->name() && $calendar->end->name() !== $planner->end->name();
    }
}
