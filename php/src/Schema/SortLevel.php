<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class SortLevel extends WireObject
{
    public function __construct(
        public bool $descending,
        public string $name,
    ) {}
}
