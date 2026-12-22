<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ValueColor extends WireObject
{
    public function __construct(
        public Color|CustomColor $color,
        public mixed $value,
    ) {}
}
