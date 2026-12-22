<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class AuthEmailVerificationPromptProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public string $email,
    ) {}
}
