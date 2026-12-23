<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user replaced the recovery codes of their authenticator app, which the event never holds. The old codes stopped working. */
final readonly class RecoveryCodesRegenerated
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
