<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class CollaborationUpdate extends WireObject
{
    public function __construct(
        public string $update,
        public bool|Absent $initial = Absent::Property,
    ) {}
}
