<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CheckboxColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'CheckboxColumn'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public bool|Absent $withoutOptimistic = Absent::Property,
    ) {}
}
