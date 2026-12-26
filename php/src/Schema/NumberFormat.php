<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class NumberFormat extends WireObject
{
    public function __construct(
        public bool|Absent $compact = Absent::Property,
        public string|Absent $currency = Absent::Property,
        public int|Absent $decimalPlaces = Absent::Property,
        public int|Absent $divideBy = Absent::Property,
        public string|Absent $locale = Absent::Property,
        public bool|Absent $minorUnits = Absent::Property,
    ) {}
}
