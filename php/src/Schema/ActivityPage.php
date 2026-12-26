<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityPage extends WireObject
{
    /**
     * @param  list<ActivityEntry>  $data
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public array $data,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
