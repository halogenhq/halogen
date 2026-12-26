<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RepeatableEntryColumn extends WireObject
{
    public function __construct(
        public string $label,
        public Alignment|Absent $alignment = Absent::Property,
        public bool|Absent $hiddenHeaderLabel = Absent::Property,
        public string|Absent $width = Absent::Property,
        public bool|Absent $wrapHeader = Absent::Property,
    ) {}
}
