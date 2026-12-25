<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenChart extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'chart'];

    /** @param  Map<mixed>|Absent  $filters */
    public function __construct(
        public ScreenAggregate $aggregate,
        public ScreenChartType $chart,
        public string $resource,
        public string|Absent $by = Absent::Property,
        public string|Absent $column = Absent::Property,
        public string|Absent $date = Absent::Property,
        public Map|Absent $filters = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public ScreenInterval|Absent $interval = Absent::Property,
        public int|Absent $last = Absent::Property,
        public string|Absent $lens = Absent::Property,
        public int|string|Absent $parent = Absent::Property,
        public string|Absent $search = Absent::Property,
        public string|Absent $tab = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
