<?php

declare(strict_types=1);

namespace Halogen\Schema;

use Illuminate\Contracts\Pagination\CursorPaginator;
use Illuminate\Contracts\Pagination\Paginator;

/** @internal */
final readonly class ResourcesIndexProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'widgetData'];

    /**
     * @param  Map<mixed>  $widgetData
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>  $actionStates
     * @param  Map<ColumnSummary>|null|Absent  $allSummaries
     * @param  list<BoardColumnRecords>|null|Absent  $boardColumns
     * @param  Map<list<string>>|null|Absent  $bulkActions
     * @param  Map<list<RecordAbility>>|Absent  $can
     * @param  Map<FilterForm>|Absent  $filterForms
     * @param  Map<list<FilterIndicator>>|Absent  $filterIndicators
     * @param  list<Filter>|null|Absent  $filters
     * @param  list<Widget>  $footerWidgets
     * @param  list<RecordGroup>|null|Absent  $groups
     * @param  list<ActionItem>  $headerActions
     * @param  list<Widget>  $headerWidgets
     * @param  Map<ResourceRecord>|null|Absent  $lazyStates
     * @param  Map<ColumnSummary>|null|Absent  $pageSummaries
     * @param  Map<Map<RecordActionState>>|null|Absent  $recordActions
     * @param  Map<list<IconElement>>|Absent  $recordIconNodes
     * @param  Map<null|string>|null|Absent  $recordParents
     * @param  Map<null|string>|null|Absent  $recordUrls
     * @param  Map<int|string>|null|Absent  $recordVersions
     * @param  CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>|Absent  $records
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     * @param  Map<int>|null|Absent  $tabCounts
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $actionStates,
        public bool $canCreate,
        public array $footerWidgets,
        public array $headerActions,
        public array $headerWidgets,
        public Map $widgetData = new Map,
        public Map|Absent $actionBadges = Absent::Property,
        public Map|Absent|null $allSummaries = Absent::Property,
        public array|Absent|null $boardColumns = Absent::Property,
        public Map|Absent|null $bulkActions = Absent::Property,
        public Map|Absent $can = Absent::Property,
        public Map|Absent $filterForms = Absent::Property,
        public Map|Absent $filterIndicators = Absent::Property,
        public array|Absent|null $filters = Absent::Property,
        public array|Absent|null $groups = Absent::Property,
        public PageHeading|Absent $heading = Absent::Property,
        public Map|Absent|null $lazyStates = Absent::Property,
        public Map|Absent|null $pageSummaries = Absent::Property,
        public TableQuery|Absent $query = Absent::Property,
        public Map|Absent|null $recordActions = Absent::Property,
        public Map|Absent $recordIconNodes = Absent::Property,
        public RecordModal|Absent|null $recordModal = Absent::Property,
        public Map|Absent|null $recordParents = Absent::Property,
        public Map|Absent|null $recordUrls = Absent::Property,
        public Map|Absent|null $recordVersions = Absent::Property,
        public CursorPaginator|Paginator|Absent $records = Absent::Property,
        public Resource|Absent $resource = Absent::Property,
        public SavedViews|Absent|null $savedViews = Absent::Property,
        public bool|Absent $searchCapped = Absent::Property,
        public bool|Absent $simple = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
        public Map|Absent|null $tabCounts = Absent::Property,
    ) {}
}
