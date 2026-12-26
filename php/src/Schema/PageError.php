<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PageError extends WireObject
{
    public function __construct(
        public string $message,
        public int $status,
    ) {}
}
