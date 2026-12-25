<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedList extends WireObject implements SharedContext
{
    protected const array TAGS = ['type' => 'list'];

    public function __construct(
        public string $query,
        public string $resource,
        public int|string|Absent $parent = Absent::Property,
    ) {}
}
