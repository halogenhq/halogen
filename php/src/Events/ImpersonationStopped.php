<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user who acted as another is back in their own account. */
final readonly class ImpersonationStopped
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public int|string|null $impersonated,
        public ?string $ip,
    ) {}
}
