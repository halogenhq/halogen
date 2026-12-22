<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class SummaryIcon extends WireObject
{
    public function __construct(
        public mixed $value,
        public int $count,
    ) {}
}
