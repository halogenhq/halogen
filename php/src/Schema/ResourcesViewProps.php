<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ResourcesViewProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'widgetData', 'relationManagerTables'];

    /**
     * @param  Map<mixed>  $widgetData
     * @param  Map<RelationManagerTable>  $relationManagerTables
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>  $actionStates
     * @param  Map<Map<string>>|null|Absent  $downloadUrls
     * @param  Map<string>  $entryUrls
     * @param  Map<Map<FileDetails>>|Absent  $fileDetails
     * @param  Map<Map<string>>|null|Absent  $fileUrls
     * @param  list<Widget>  $footerWidgets
     * @param  list<ActionItem>  $headerActions
     * @param  list<Widget>  $headerWidgets
     * @param  Map<EntryStates>|null|Absent  $lazyEntries
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|null|Absent  $optionLabels
     * @param  Map<NavigationBadge>|null|Absent  $relationManagerBadges
     * @param  list<RelationManagerTab>  $relationManagers
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $actionStates,
        public bool $canView,
        public Map $entryUrls,
        public array $footerWidgets,
        public array $headerActions,
        public array $headerWidgets,
        public ResourceRecord $record,
        public array $relationManagers,
        public Map $widgetData = new Map,
        public Map $relationManagerTables = new Map,
        public Map|Absent $actionBadges = Absent::Property,
        public ActivityPage|Absent|null $activity = Absent::Property,
        public string|Absent|null $activityUrl = Absent::Property,
        public AiAccessState|Absent|null $aiAccess = Absent::Property,
        public Discussion|Absent|null $discussion = Absent::Property,
        public Map|Absent|null $downloadUrls = Absent::Property,
        public Map|Absent $fileDetails = Absent::Property,
        public Map|Absent|null $fileUrls = Absent::Property,
        public bool|Absent $hasActivity = Absent::Property,
        public PageHeading|Absent $heading = Absent::Property,
        public Map|Absent|null $lazyEntries = Absent::Property,
        public Map|Absent|null $optionLabels = Absent::Property,
        public RecordNavigation|Absent|null $recordNavigation = Absent::Property,
        public Map|Absent|null $relationManagerBadges = Absent::Property,
        public bool|Absent $relationManagersCombined = Absent::Property,
        public Resource|Absent $resource = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
    ) {}
}
