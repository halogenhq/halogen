<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class HostPageProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /**
     * @param  list<ActionItem>  $headerActions
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>|Absent  $actionStates
     * @param  list<Breadcrumb>|Absent  $breadcrumbs
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public string $title,
        public mixed $props,
        public array $headerActions,
        public Width|Absent|null $maxContentWidth = Absent::Property,
        public Map|Absent $actionBadges = Absent::Property,
        public Map|Absent $actionStates = Absent::Property,
        public array|Absent $breadcrumbs = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
    ) {}
}
