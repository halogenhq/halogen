<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AppAuthenticationSecret extends WireObject
{
    public function __construct(
        public string $secret,
        public string $url,
    ) {}
}
