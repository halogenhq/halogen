<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Chart extends WireObject
{
    /**
     * @param  list<ChartDataset>  $datasets
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<string>  $labels
     */
    public function __construct(
        public array $datasets,
        public array $labels,
        public ChartType $type,
        public bool|Absent $collapsible = Absent::Property,
        public Curve|Absent $curve = Absent::Property,
        public WidgetEmptyState|Absent $emptyState = Absent::Property,
        public ChartFilter|Absent $filter = Absent::Property,
        public bool|Absent $horizontal = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Interval|Absent $interval = Absent::Property,
        public string|Absent $locale = Absent::Property,
        public int|Absent $maxHeight = Absent::Property,
        public bool|Absent $partial = Absent::Property,
        public bool|Absent $stacked = Absent::Property,
        public NumberFormat|Absent $yAxis = Absent::Property,
    ) {}
}
