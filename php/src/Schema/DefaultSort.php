<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DefaultSort extends WireObject
{
    public function __construct(
        public string $column,
        public bool $descending,
    ) {}
}
