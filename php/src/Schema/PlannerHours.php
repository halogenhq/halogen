<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PlannerHours extends WireObject
{
    public function __construct(
        public string $from,
        public string $until,
    ) {}
}
