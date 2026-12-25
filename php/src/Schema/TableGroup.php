<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableGroup extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public bool|Absent $date = Absent::Property,
        public bool|Absent $descending = Absent::Property,
    ) {}
}
