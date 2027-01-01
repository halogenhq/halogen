<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class UnavailableTime extends WireObject
{
    public function __construct(
        public string $end,
        public string $start,
    ) {}
}
