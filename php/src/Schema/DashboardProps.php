<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DashboardProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'widgetData'];

    /**
     * @param  Map<mixed>  $widgetData
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>|Absent  $actionStates
     * @param  list<Breadcrumb>|Absent  $breadcrumbs
     * @param  Map<string>|null|Absent  $filterErrors
     * @param  Map<mixed>|null|Absent  $filters
     * @param  list<HiddenResource>|Absent  $hiddenResources
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|null|Absent  $optionLabels
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $widgetData = new Map,
        public Map|Absent $actionBadges = Absent::Property,
        public Map|Absent $actionStates = Absent::Property,
        public array|Absent $breadcrumbs = Absent::Property,
        public Dashboard|Absent|null $dashboard = Absent::Property,
        public Map|Absent|null $filterErrors = Absent::Property,
        public Map|Absent|null $filters = Absent::Property,
        public HomeGuide|Absent $guide = Absent::Property,
        public array|Absent $hiddenResources = Absent::Property,
        public Map|Absent|null $optionLabels = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
    ) {}
}
