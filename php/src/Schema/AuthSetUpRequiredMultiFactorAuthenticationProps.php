<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthSetUpRequiredMultiFactorAuthenticationProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public MultiFactorAuthenticationState $multiFactorAuthentication,
        public string|Absent|null $continueUrl = Absent::Property,
    ) {}
}
