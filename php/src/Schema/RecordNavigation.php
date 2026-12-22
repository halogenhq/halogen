<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class RecordNavigation extends WireObject
{
    public function __construct(
        public ?string $previous,
        public ?string $next,
        public ?int $position,
        public ?int $total,
    ) {}
}
