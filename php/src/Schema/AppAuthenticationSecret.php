<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class AppAuthenticationSecret extends WireObject
{
    public function __construct(
        public string $secret,
        public string $url,
    ) {}
}
