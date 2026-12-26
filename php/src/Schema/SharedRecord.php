<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedRecord extends WireObject implements SharedContext
{
    protected const array TAGS = ['type' => 'record'];

    public function __construct(
        public int|string $key,
        public string $resource,
        public int|string|Absent $parent = Absent::Property,
    ) {}
}
