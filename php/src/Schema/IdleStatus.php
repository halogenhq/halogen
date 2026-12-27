<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IdleStatus extends WireObject
{
    public function __construct(
        public int $secondsLeft,
    ) {}
}
