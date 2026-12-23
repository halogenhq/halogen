<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user confirmed their password, for what asks for it again. */
final readonly class PasswordConfirmed
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
