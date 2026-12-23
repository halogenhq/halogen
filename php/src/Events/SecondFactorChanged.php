<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user turned a second factor of theirs on or off, or added or removed a passkey. */
final readonly class SecondFactorChanged
{
    /** @param string $factor `app`, `email` or `passkey`. */
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public string $factor,
        public bool $isEnabled,
        public ?string $ip,
    ) {}
}
