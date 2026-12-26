<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FilterBase extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public bool|Absent $alwaysOn = Absent::Property,
        public bool|Absent $promoted = Absent::Property,
    ) {}
}
