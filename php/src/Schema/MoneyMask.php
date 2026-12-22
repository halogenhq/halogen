<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class MoneyMask extends WireObject
{
    public function __construct(
        public string $decimal,
        public int $precision,
        public string $thousands,
    ) {}
}
