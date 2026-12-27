<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A panel with `idleTimeout()` logged a user out. */
final readonly class LoggedOutForInactivity
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
