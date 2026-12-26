<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class UserMenu extends WireObject
{
    /**
     * @param  list<list<MenuItem>>|Absent  $groups
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public array|Absent $groups = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public UserMenuPosition|Absent $position = Absent::Property,
    ) {}
}
