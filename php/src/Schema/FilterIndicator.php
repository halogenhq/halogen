<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class FilterIndicator extends WireObject
{
    public function __construct(
        public string $label,
        public string|Absent $field = Absent::Property,
        public bool|Absent $removable = Absent::Property,
    ) {}
}
