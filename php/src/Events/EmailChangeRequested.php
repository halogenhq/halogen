<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user asked for another email address. */
final readonly class EmailChangeRequested
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
