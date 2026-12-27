<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableTree extends WireObject
{
    public function __construct(
        public int|Absent $maxDepth = Absent::Property,
    ) {}
}
