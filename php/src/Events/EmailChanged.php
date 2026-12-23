<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user opened the link that makes a new email address theirs. */
final readonly class EmailChanged
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
