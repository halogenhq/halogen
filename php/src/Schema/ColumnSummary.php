<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnSummary extends WireObject
{
    /**
     * @param  Map<float|int|null|string>|Absent  $custom
     * @param  list<SummaryIcon>|Absent  $icons
     */
    public function __construct(
        public float|int|string|Absent|null $average = Absent::Property,
        public Map|Absent $custom = Absent::Property,
        public int|Absent $count = Absent::Property,
        public array|Absent $icons = Absent::Property,
        public SummaryRange|Absent $range = Absent::Property,
        public float|int|string|Absent|null $sum = Absent::Property,
    ) {}
}
