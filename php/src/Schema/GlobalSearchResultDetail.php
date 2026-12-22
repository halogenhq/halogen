<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class GlobalSearchResultDetail extends WireObject
{
    public function __construct(
        public string $label,
        public string $value,
    ) {}
}
