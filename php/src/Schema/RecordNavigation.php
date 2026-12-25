<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordNavigation extends WireObject
{
    public function __construct(
        public ?string $next,
        public ?int $position,
        public ?string $previous,
        public ?int $total,
    ) {}
}
