<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ChartPoint extends WireObject
{
    public function __construct(
        public float|int $x,
        public float|int $y,
        public float|int|Absent $r = Absent::Property,
    ) {}
}
