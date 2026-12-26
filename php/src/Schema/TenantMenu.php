<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TenantMenu extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<MenuItem>|Absent  $items
     */
    public function __construct(
        public MenuItem|Absent $billing = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public array|Absent $items = Absent::Property,
        public MenuItem|Absent $profile = Absent::Property,
        public MenuItem|Absent $registration = Absent::Property,
        public bool|Absent $withoutSwitcher = Absent::Property,
    ) {}
}
