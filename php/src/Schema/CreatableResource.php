<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CreatableResource extends WireObject
{
    public function __construct(
        public string $modelLabel,
        public string $url,
    ) {}
}
