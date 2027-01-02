<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ImageColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'ImageColumn'];

    protected const array SPREADS = ['columnBase'];

    public function __construct(
        public ColumnBase $columnBase,
        public string|Absent $alt = Absent::Property,
        public bool|Absent $circular = Absent::Property,
        public bool|Absent $decorative = Absent::Property,
        public string|Absent $defaultUrl = Absent::Property,
        public int|Absent $imageWidth = Absent::Property,
        public bool|Absent $lazy = Absent::Property,
        public int|Absent $limit = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public bool|Absent $openable = Absent::Property,
        public int|Absent $overlap = Absent::Property,
        public int|Absent $ring = Absent::Property,
        public int|Absent $size = Absent::Property,
        public bool|Absent $square = Absent::Property,
        public bool|Absent $stacked = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
