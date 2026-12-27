<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user logged out every device but the one they are on, from their profile. */
final readonly class OtherDevicesLoggedOut
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?string $ip,
    ) {}
}
