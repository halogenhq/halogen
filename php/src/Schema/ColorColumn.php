<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColorColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'ColorColumn'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public bool|Absent $copyable = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
