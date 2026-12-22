<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ActionGroup extends WireObject implements ActionItem
{
    /** @param  list<ActionItem>  $group */
    public function __construct(
        public array $group,
        public NavigationBadge|Absent $badge = Absent::Property,
        public bool|Absent $buttonGroup = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public DropdownPlacement|Absent $dropdownPlacement = Absent::Property,
        public Width|Absent $dropdownWidth = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public IconPosition|Absent $iconPosition = Absent::Property,
        public string|Absent $label = Absent::Property,
        public ContainerSize|Absent $labeledFrom = Absent::Property,
        public int|Absent $maxHeight = Absent::Property,
        public bool|Absent $outlined = Absent::Property,
        public ActionSize|Absent $size = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public ActionView|Absent $view = Absent::Property,
    ) {}
}
