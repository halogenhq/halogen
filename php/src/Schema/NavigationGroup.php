<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class NavigationGroup extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<NavigationItem>  $items
     */
    public function __construct(
        public array $items,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public string|Absent $label = Absent::Property,
    ) {}
}
