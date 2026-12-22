<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ValueLabel extends WireObject
{
    public function __construct(
        public string $label,
        public mixed $value,
    ) {}
}
