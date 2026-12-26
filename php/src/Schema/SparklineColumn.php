<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SparklineColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'SparklineColumn'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public Color|CustomColor|Absent $color = Absent::Property,
        public bool|Absent $lazy = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
    ) {}
}
