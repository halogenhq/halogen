<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SummaryIcon extends WireObject
{
    public function __construct(
        public int $count,
        public mixed $value,
    ) {}
}
