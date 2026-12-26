<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordActionState extends WireObject
{
    /** @param  Map<mixed>|Absent  $optimistic */
    public function __construct(
        public string|Absent $authorizationNotification = Absent::Property,
        public NavigationBadge|Absent $badge = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public bool|Absent $disabled = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $label = Absent::Property,
        public Map|Absent $optimistic = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public string|Absent $url = Absent::Property,
        public int|string|Absent $version = Absent::Property,
    ) {}
}
