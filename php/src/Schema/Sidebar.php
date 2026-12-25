<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Sidebar extends WireObject
{
    public function __construct(
        public ScreenSize|Absent $breakpoint = Absent::Property,
        public string|Absent $collapsedWidth = Absent::Property,
        public SidebarCollapsible|Absent $collapsible = Absent::Property,
        public bool|Absent $isCollapsed = Absent::Property,
        public string|Absent $width = Absent::Property,
    ) {}
}
