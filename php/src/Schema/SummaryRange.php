<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class SummaryRange extends WireObject
{
    public function __construct(
        public int|float|string|null $min,
        public int|float|string|null $max,
    ) {}
}
