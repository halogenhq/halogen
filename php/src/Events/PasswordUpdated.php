<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user changed their password on their profile. */
final readonly class PasswordUpdated
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
