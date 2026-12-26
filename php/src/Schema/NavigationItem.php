<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class NavigationItem extends WireObject
{
    /** @param  list<NavigationItem>|Absent  $children */
    public function __construct(
        public string $activePattern,
        public string $label,
        public string $url,
        public CustomIcon|Icon|Absent $activeIcon = Absent::Property,
        public array|Absent $children = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public bool|Absent $isCluster = Absent::Property,
        public Live|Absent $live = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public int|Absent $sort = Absent::Property,
    ) {}
}
