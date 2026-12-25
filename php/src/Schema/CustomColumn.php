<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CustomColumn extends WireObject implements Column
{
    protected const array TAGS = ['custom' => 'column'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public string $component,
        public mixed $props,
        public string|Absent $description = Absent::Property,
        public bool|Absent $lazy = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
    ) {}
}
