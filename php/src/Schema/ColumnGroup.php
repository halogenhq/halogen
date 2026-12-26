<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnGroup extends WireObject
{
    /** @param  list<string>  $columns */
    public function __construct(
        public array $columns,
        public string $label,
        public Alignment|Absent $alignment = Absent::Property,
        public bool|Absent $wrapHeader = Absent::Property,
    ) {}
}
