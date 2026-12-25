<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedSelection extends WireObject implements SharedContext
{
    protected const array TAGS = ['type' => 'selection'];

    /** @param  Map<mixed>  $selection */
    public function __construct(
        public string $resource,
        public Map $selection,
        public int|string|Absent $parent = Absent::Property,
        public string|Absent $query = Absent::Property,
    ) {}
}
