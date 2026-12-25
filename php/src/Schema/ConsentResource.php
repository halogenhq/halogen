<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConsentResource extends WireObject
{
    public function __construct(
        public string $label,
        public string $slug,
    ) {}
}
