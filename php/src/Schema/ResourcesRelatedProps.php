<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ResourcesRelatedProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'widgetData', 'relationManagerTables'];

    /**
     * @param  Map<mixed>  $widgetData
     * @param  Map<RelationManagerTable>  $relationManagerTables
     * @param  list<Breadcrumb>  $breadcrumbs
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public array $breadcrumbs,
        public ResourceRecord $record,
        public RelationManagerTab $relation,
        public string $title,
        public Map $widgetData = new Map,
        public Map $relationManagerTables = new Map,
        public Resource|Absent $resource = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
    ) {}
}
