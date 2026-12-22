<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class PageError extends WireObject
{
    public function __construct(
        public string $message,
        public int $status,
    ) {}
}
