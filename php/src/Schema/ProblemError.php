<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ProblemError extends WireObject
{
    public function __construct(
        public string $detail,
        public string|Absent $pointer = Absent::Property,
    ) {}
}
