<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user who is logged in gave a wrong password where a page asked for it again. */
final readonly class PasswordConfirmationFailed
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
