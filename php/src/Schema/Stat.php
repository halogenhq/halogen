<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Stat extends WireObject
{
    /**
     * @param  list<float|int>|Absent  $chart
     * @param  Map<FormattedValue>|Absent  $descriptionValues
     * @param  list<string>|Absent  $ranges
     */
    public function __construct(
        public string $label,
        public float|int|string|null $value,
        public array|Absent $chart = Absent::Property,
        public Color|CustomColor|Absent $chartColor = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public StatComparison|Absent $comparison = Absent::Property,
        public string|Absent $description = Absent::Property,
        public Color|CustomColor|Absent $descriptionColor = Absent::Property,
        public CustomIcon|Icon|Absent $descriptionIcon = Absent::Property,
        public Map|Absent $descriptionValues = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public NumberFormat|Absent $numeric = Absent::Property,
        public StatProgress|Absent $progress = Absent::Property,
        public string|Absent $range = Absent::Property,
        public array|Absent $ranges = Absent::Property,
        public string|Absent $url = Absent::Property,
        public ValueFormat|Absent $valueFormat = Absent::Property,
    ) {}
}
