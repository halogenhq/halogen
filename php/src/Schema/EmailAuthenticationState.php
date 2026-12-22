<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class EmailAuthenticationState extends WireObject
{
    public function __construct(
        public int $codeLength,
        public bool $isEnabled,
    ) {}
}
