<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToggleColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'ToggleColumn'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public Color|CustomColor|Absent $offColor = Absent::Property,
        public CustomIcon|Icon|Absent $offIcon = Absent::Property,
        public Color|CustomColor|Absent $onColor = Absent::Property,
        public CustomIcon|Icon|Absent $onIcon = Absent::Property,
        public bool|Absent $withoutOptimistic = Absent::Property,
    ) {}
}
