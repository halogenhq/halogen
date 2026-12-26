<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ResourcesCreateProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /**
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>  $actionStates
     * @param  Map<RecordActionState>  $formActions
     * @param  list<ActionItem>  $headerActions
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>  $optionLabels
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $actionStates,
        public Map $formActions,
        public array $headerActions,
        public Map $optionLabels,
        public Map|Absent $actionBadges = Absent::Property,
        public PageHeading|Absent $heading = Absent::Property,
        public Resource|Absent $resource = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
    ) {}
}
