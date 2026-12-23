<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user deleted their own account. */
final readonly class AccountDeleted
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
