<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class GlobalSearch extends WireObject
{
    public function __construct(
        public int $debounce,
        public string $keyBindings,
    ) {}
}
