<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenStat extends WireObject
{
    /** @param  Map<mixed>|Absent  $filters */
    public function __construct(
        public ScreenAggregate $aggregate,
        public string $label,
        public string $resource,
        public string|Absent $column = Absent::Property,
        public string|Absent $date = Absent::Property,
        public int|Absent $days = Absent::Property,
        public Map|Absent $filters = Absent::Property,
        public string|Absent $lens = Absent::Property,
        public int|string|Absent $parent = Absent::Property,
        public string|Absent $search = Absent::Property,
        public string|Absent $tab = Absent::Property,
    ) {}
}
