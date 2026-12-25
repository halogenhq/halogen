<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Broadcasting extends WireObject
{
    public function __construct(
        public string $authEndpoint,
        public bool $forceTls,
        public string $key,
        public string $wsHost,
        public int $wsPort,
    ) {}
}
