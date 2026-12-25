<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StatComparison extends WireObject
{
    public function __construct(
        public float|int|null $change,
        public int $days,
    ) {}
}
