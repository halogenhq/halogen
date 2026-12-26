<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PasswordConfirmationStatus extends WireObject
{
    public function __construct(
        public bool $confirmed,
    ) {}
}
