<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user began to act as another. */
final readonly class ImpersonationStarted
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public int|string|null $impersonated,
        public ?string $ip,
    ) {}
}
