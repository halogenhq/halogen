<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ImageEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'ImageEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public string|Absent $alt = Absent::Property,
        public bool|Absent $circular = Absent::Property,
        public bool|Absent $decorative = Absent::Property,
        public string|Absent $defaultUrl = Absent::Property,
        public int|Absent $imageWidth = Absent::Property,
        public int|Absent $limit = Absent::Property,
        public bool|Absent $openable = Absent::Property,
        public int|Absent $overlap = Absent::Property,
        public int|Absent $ring = Absent::Property,
        public int|Absent $size = Absent::Property,
        public bool|Absent $square = Absent::Property,
        public bool|Absent $stacked = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
