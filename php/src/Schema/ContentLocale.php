<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ContentLocale extends WireObject
{
    public function __construct(
        public string $code,
        public string $label,
    ) {}
}
