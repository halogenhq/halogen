<?php

declare(strict_types=1);

namespace Halogen\Events;

/** The old address's link kept an email address, or put it back. */
final readonly class EmailChangeReverted
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
