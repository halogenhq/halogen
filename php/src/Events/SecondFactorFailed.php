<?php

declare(strict_types=1);

namespace Halogen\Events;

/** An answer to the challenge of a second factor didn't pass. */
final readonly class SecondFactorFailed
{
    /** @param string|null $factor `app`, `email`, `passkey`, `recovery_code` or a provider's own ID. Null when the user has no such factor. */
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $factor,
        public ?string $ip,
        /** Whether the panel refused an answer to the same challenge before. The activity log keeps the first one alone. */
        public bool $isRepeated = false,
    ) {}
}
