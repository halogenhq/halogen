<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthConfirmPasswordProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'passwordConfirmation'];

    public function __construct(
        public SharedProps $sharedProps,
        public PasswordConfirmation $passwordConfirmation,
    ) {}
}
