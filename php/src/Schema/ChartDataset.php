<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ChartDataset extends WireObject
{
    /**
     * @param  list<float|int>|Absent  $data
     * @param  list<ChartPoint>|Absent  $points
     * @param  list<null|string>|Absent  $urls
     */
    public function __construct(
        public string $label,
        public Color|CustomColor|Absent $color = Absent::Property,
        public array|Absent $data = Absent::Property,
        public array|Absent $points = Absent::Property,
        public array|Absent $urls = Absent::Property,
    ) {}
}
