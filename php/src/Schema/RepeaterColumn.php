<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RepeaterColumn extends WireObject
{
    public function __construct(
        public string $label,
        public Alignment|Absent $alignment = Absent::Property,
        public bool|Absent $hiddenHeaderLabel = Absent::Property,
        public bool|Absent $required = Absent::Property,
        public string|Absent $width = Absent::Property,
        public bool|Absent $wrapHeader = Absent::Property,
    ) {}
}
