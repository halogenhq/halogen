<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A panel with `loginLifetime()` logged a user out at the end of their login. */
final readonly class LoginExpired
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
