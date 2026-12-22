<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ColumnSummary extends WireObject
{
    /**
     * @param  list<SummaryIcon>|Absent  $icons
     * @param  Map<int|float|string|null>|Absent  $custom
     */
    public function __construct(
        public int|float|string|Absent|null $sum = Absent::Property,
        public int|float|string|Absent|null $average = Absent::Property,
        public int|Absent $count = Absent::Property,
        public SummaryRange|Absent $range = Absent::Property,
        public array|Absent $icons = Absent::Property,
        public Map|Absent $custom = Absent::Property,
    ) {}
}
