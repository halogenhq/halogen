<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExportColumn extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public bool|Absent $selected = Absent::Property,
    ) {}
}
