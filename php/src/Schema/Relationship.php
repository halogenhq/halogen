<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Relationship extends WireObject
{
    public function __construct(
        public string $titleAttribute,
        public bool|Absent $ignoreRecord = Absent::Property,
        public bool|Absent $preload = Absent::Property,
    ) {}
}
