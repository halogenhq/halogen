<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ImageDimensions extends WireObject
{
    public function __construct(
        public int|Absent $maxHeight = Absent::Property,
        public int|Absent $maxWidth = Absent::Property,
        public int|Absent $minHeight = Absent::Property,
        public int|Absent $minWidth = Absent::Property,
    ) {}
}
