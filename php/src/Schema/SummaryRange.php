<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SummaryRange extends WireObject
{
    public function __construct(
        public float|int|string|null $max,
        public float|int|string|null $min,
    ) {}
}
