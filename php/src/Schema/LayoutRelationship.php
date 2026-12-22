<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class LayoutRelationship extends WireObject
{
    public function __construct(
        public string $key,
        public string $label,
        public string $name,
    ) {}
}
