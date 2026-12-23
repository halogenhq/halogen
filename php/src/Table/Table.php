<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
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
use Halogen\Entries\Infolist;
use Halogen\Schema;
use Halogen\Schema\Color;
use Halogen\Schema\ColumnLayout;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\EmptyStateComponent;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\RecordClick;
use Halogen\Schema\TableDensity;
use Halogen\Schema\Width;
use Halogen\Support\Responsive;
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
    public private(set) ?string $emptyStateHeading = null;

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
    public private(set) ?string $searchPlaceholder = null;

    /** @internal */
    public private(set) ?int $searchDebounce = null;

    /** @internal */
    public private(set) bool $searchesOnBlur = false;

    /** @internal */
    public private(set) bool $offersAllRecords = false;

    /** @internal */
    public private(set) bool $hasExtremeLinks = false;

    /** @internal */
    public private(set) bool $pausesPolling = false;

    /** @internal */
    public private(set) ?EmptyStateComponent $emptyState = null;

    /**
     * @internal
     *
     * @var list<Column>
     */
    public readonly array $columns;

    /** @internal */
    public private(set) ?Board $board = null;

    /** @internal */
    public private(set) ?Calendar $calendar = null;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $position = null;

    /** @param list<Laid> $laid */
    private function __construct(private readonly array $laid)
    {
        $this->columns = array_merge([], ...array_map(fn (Laid $part): array => $part->columns(), $laid));
        $this->recordActions = [ActionGroup::make([EditAction::make(), DeleteAction::make()])];
        $this->toolbarActions = [DeleteBulkAction::make()];
    }

    /** @param list<Column|ColumnGroup|CardLayout> $columns With a `Split`, a `Stack` or a `Panel`, the list shows each record as a card. */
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
        $table->isReadOnly = true;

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
     * Offers actions of `indexHeaderActions()` in an empty list too.
     *
     * @param  class-string<HasDefinition<*, *>>  $action
     * @param  class-string<HasDefinition<*, *>>  ...$others
     */
    public function emptyStateActions(string $action, string ...$others): self
    {
        $this->emptyStateActions = array_values([$action, ...$others]);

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

    /** @param int|array<string, int> $columns How many cards show side by side, by the size of their container. */
    public function contentGrid(int|array $columns): self
    {
        $this->contentGrid = Responsive::counts($columns);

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

    /**
     * Lets a user whom the policy's `reorder` allows put the records in order, which the column keeps from one on. The table
     * sorts by the column alone, on one page.
     *
     * @param  ModelColumn<Model, int>  $position
     */
    public function reorderable(ModelColumn $position): self
    {
        $this->position = $position;

        return $this;
    }

    /** Reads the records after the page shows, for a table whose query is slow. */
    public function lazyLoaded(): self
    {
        $this->isLazyLoaded = true;

        return $this;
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

    /** Leaves "Create & create another" out of the create page. */
    public function withoutSavedViews(): self
    {
        $this->hasSavedViews = false;

        return $this;
    }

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
     * @param  Closure(TModel): (Color|null)  $color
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
        $this->recordUrl = fn (): null => null;

        return $this;
    }

    public function searchPlaceholder(string $placeholder): self
    {
        $this->searchPlaceholder = $placeholder;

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

    /** Shows the records on one page, of up to `maxSelectableRecords()`. */
    public function withoutPagination(): self
    {
        $this->pagination = Pagination::None;

        return $this;
    }

    /** Lets the user pause and resume `poll()`. */
    public function pollingToggle(): self
    {
        $this->pausesPolling = true;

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

        return $this;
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
        return array_any($this->laid, fn (Laid $part): bool => $part instanceof CardLayout)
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
        return $this->offersAllRecords ? array_values(array_unique([...array_filter($this->pageSizes, fn (int $size): bool => $size < $this->maxSelectableRecords), $this->maxSelectableRecords])) : $this->pageSizes;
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
        $smallest = $this->pageSizes === [] ? 0 : min($this->pageSizes);
        $largest = $this->pageSizes === [] ? 0 : max($this->pageSizes);
        $isLaidOut = array_any($this->laid, fn (Laid $part): bool => $part instanceof CardLayout);
        $groups = array_map(fn (Group $group): string => $group->name(), $this->groups);
        $laidOut = array_merge([], ...array_map(fn (FiltersFormPart $part): array => $part->names(), $this->filtersFormSchema));
        $unknown = array_diff($laidOut, array_map(fn (Filter $filter): string => $filter->name, $this->filters));
        $promoted = count(array_filter($this->filters, fn (Filter $filter): bool => $filter->isPromoted));

        return array_keys(array_filter([
            'paginated() needs a size of one record at least.' => $smallest < 1,
            "a page of {$largest} records is more than the {$this->maxSelectableRecords} that a selection takes. Lower it, or raise maxSelectableRecords()." => $largest > $this->maxSelectableRecords,
            "defaultPaginationPageOption() [{$this->defaultPageSize}] is none of the page sizes." => $this->defaultPageSize !== null && ! in_array($this->defaultPageSize, $this->pageSizes, true),
            'a column has a heading of a ColumnGroup, and a card has none. Keep the group, or the Split, the Stack and the Panel.' => $isLaidOut && array_any($this->laid, fn (Laid $part): bool => $part instanceof ColumnGroup),
            'contentGrid() lays cards side by side, and the table has rows. Lay the columns out in a Split, a Stack or a Panel.' => $this->contentGrid !== null && ! $isLaidOut,
            'expandSingle() and a click that expands need what a row opens on: call expand().' => $this->expansion === null && ($this->expandsSingle || $this->recordClick === RecordClick::Expand),
            'expand() takes entries that no fields are among.' => $this->expansion?->hasFields() ?? false,
            'pollingToggle() needs a poll() to pause.' => $this->pausesPolling && $this->pollingSeconds === null,
            'searchDebounce() is under zero.' => $this->searchDebounce !== null && $this->searchDebounce < 0,
            'allPaginationPageOption() needs pages to choose.' => $this->offersAllRecords && $this->pagination === Pagination::None,
            'extremePaginationLinks() needs numbered pages.' => $this->hasExtremeLinks && $this->pagination !== Pagination::Numbered,
            'emptyState() takes the place of the heading, the description, the icon and the actions of the empty list.' => $this->emptyState !== null
                && ($this->emptyStateHeading !== null || $this->emptyStateDescription !== null || $this->emptyStateIcon !== null || $this->emptyStateActions !== []),
            'poll() needs a second at least.' => $this->pollingSeconds !== null && $this->pollingSeconds < 1,
            // A list has room for this many beside its search.
            "{$promoted} filters are promoted(). Keep three at most." => $promoted > 3,
            'a filter is promoted(), and filtersLayout() shows it on the page already.' => $promoted > 0 && ! in_array($this->filtersLayout, [FiltersLayout::Dropdown, FiltersLayout::Modal], true),
            "filtersFormMaxHeight() [{$this->filtersFormMaxHeight}] is no height such as 24rem or 60vh." => $this->filtersFormMaxHeight !== null && preg_match('/^(?=.*[1-9])\d+(\.\d+)?(px|rem|em|vh|dvh|svh)$/D', $this->filtersFormMaxHeight) !== 1,
            'filtersFormSchema() lays a filter out twice.' => count(array_unique($laidOut)) < count($laidOut),
            'filtersFormSchema() names '.implode(' and ', $unknown).', which no filter is.' => $unknown !== [],
            'board() loads more of each column on its own, and calendar() every record of its days. Drop them, or the pages by cursor.' => ($this->board !== null || $this->calendar !== null) && $this->pagination->isByCursor(),
            'reorderable() needs defaultSort() by its column alone.' => $this->position !== null && array_map(fn (Sort $level): ?string => $level->column?->name(), $this->defaultSort) !== [$this->position->name()],
            'reorderable() needs every record on one page: call withoutPagination().' => $this->position !== null && $this->pagination !== Pagination::None,
            'reorderable() orders the whole list, and a group has an order of its own. Drop the groups.' => $this->position !== null && $this->groups !== [],
            'two groups are of one column.' => count(array_unique($groups)) < count($groups),
            "defaultGroup() [{$this->defaultGroup}] is none of the groups()." => $this->defaultGroup !== null && ! in_array($this->defaultGroup, $groups, true),
            'two tabs have one name.' => count(array_unique($tabs)) < count($tabs),
            'a tab has no name.' => in_array('', $tabs, true),
            "defaultTab() [{$this->defaultTab}] is none of the tabs." => $this->defaultTab !== null && ! in_array($this->defaultTab, $tabs, true),
        ]));
    }
}
