<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Table extends WireObject
{
    /**
     * @param  list<ColumnGroup>|Absent  $columnGroups
     * @param  list<Column>  $columns
     * @param  list<ColumnLayout>|Absent  $columnsLayout
     * @param  Map<int>|Absent  $contentGrid
     * @param  list<DefaultSort>|Absent  $defaultSortThen
     * @param  list<string>|Absent  $emptyStateActions
     * @param  list<Filter>  $filters
     * @param  Map<int>  $filtersFormColumns
     * @param  list<FiltersFormComponent>|Absent  $filtersFormSchema
     * @param  list<TableGroup>|Absent  $groups
     * @param  list<ActionItem>  $headerActions
     * @param  list<int>  $paginationPageOptions
     * @param  list<ActionItem>  $recordActions
     * @param  list<string>|Absent  $searchLabels
     * @param  list<TableTab>|Absent  $tabs
     * @param  list<ActionItem>  $toolbarActions
     */
    public function __construct(
        public array $columns,
        public int $defaultPaginationPageOption,
        public array $filters,
        public Map $filtersFormColumns,
        public FiltersLayout $filtersLayout,
        public array $headerActions,
        public int $maxSelectableRecords,
        public array $paginationPageOptions,
        public array $recordActions,
        public array $toolbarActions,
        public bool|Absent $allPaginationPageOption = Absent::Property,
        public Board|Absent $board = Absent::Property,
        public Calendar|Absent $calendar = Absent::Property,
        public bool|Absent $clientSide = Absent::Property,
        public bool|Absent $columnBorders = Absent::Property,
        public array|Absent $columnGroups = Absent::Property,
        public int|Absent $columnManagerColumns = Absent::Property,
        public ColumnManagerLayout|Absent $columnManagerLayout = Absent::Property,
        public array|Absent $columnsLayout = Absent::Property,
        public Map|Absent $contentGrid = Absent::Property,
        public int|Absent $countLimit = Absent::Property,
        public bool|Absent $createAnother = Absent::Property,
        public DefaultSort|Absent $defaultGroup = Absent::Property,
        public DefaultSort|Absent $defaultSort = Absent::Property,
        public array|Absent $defaultSortThen = Absent::Property,
        public string|Absent $defaultTab = Absent::Property,
        public bool|Absent $deferFilters = Absent::Property,
        public TableDensity|Absent $density = Absent::Property,
        public string|Absent $description = Absent::Property,
        public array|Absent $emptyStateActions = Absent::Property,
        public EmptyStateComponent|Absent $emptyStateComponent = Absent::Property,
        public string|Absent $emptyStateDescription = Absent::Property,
        public string|Absent $emptyStateHeading = Absent::Property,
        public CustomIcon|Icon|Absent $emptyStateIcon = Absent::Property,
        public bool|Absent $expandSingle = Absent::Property,
        public Infolist|Absent $expansion = Absent::Property,
        public Exporter|Absent $exporter = Absent::Property,
        public bool|Absent $extremePaginationLinks = Absent::Property,
        public string|Absent $filtersFormMaxHeight = Absent::Property,
        public array|Absent $filtersFormSchema = Absent::Property,
        public Width|Absent $filtersFormWidth = Absent::Property,
        public array|Absent $groups = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public Importer|Absent $importer = Absent::Property,
        public bool|Absent $infiniteScroll = Absent::Property,
        public bool|Absent $lazyLoaded = Absent::Property,
        public Live|Absent $live = Absent::Property,
        public FormLocales|Absent $locales = Absent::Property,
        public bool|Absent $openRecordUrlInNewTab = Absent::Property,
        public int|Absent $pollingInterval = Absent::Property,
        public bool|Absent $pollingToggle = Absent::Property,
        public bool|Absent $readOnly = Absent::Property,
        public RecordActionsPosition|Absent $recordActionsPosition = Absent::Property,
        public RecordClick|Absent $recordClick = Absent::Property,
        public bool|Absent $reorderable = Absent::Property,
        public int|Absent $searchDebounce = Absent::Property,
        public array|Absent $searchLabels = Absent::Property,
        public SearchMode|Absent $searchMode = Absent::Property,
        public bool|Absent $searchOnBlur = Absent::Property,
        public string|Absent $searchPlaceholder = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
        public bool|Absent $selectCurrentPageOnly = Absent::Property,
        public bool|Absent $selectable = Absent::Property,
        public bool|Absent $striped = Absent::Property,
        public array|Absent $tabs = Absent::Property,
        public bool|Absent $withoutPagination = Absent::Property,
        public bool|Absent $withoutQueryPersistence = Absent::Property,
        public bool|Absent $withoutSavedViews = Absent::Property,
        public bool|Absent $withoutStackedOnMobile = Absent::Property,
    ) {}
}
