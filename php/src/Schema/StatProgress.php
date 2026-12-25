<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StatProgress extends WireObject
{
    /** @param  list<ProgressThreshold>|Absent  $thresholds */
    public function __construct(
        public float|int|string|Absent $maxValue = Absent::Property,
        public array|Absent $thresholds = Absent::Property,
    ) {}
}
