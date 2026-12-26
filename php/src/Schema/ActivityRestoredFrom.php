<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityRestoredFrom extends WireObject
{
    public function __construct(
        public string $createdAt,
        public string $id,
    ) {}
}
