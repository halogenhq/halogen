<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthConfirmPasswordProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /** @param  list<MultiFactorChallengeProvider>  $providers */
    public function __construct(
        public SharedProps $sharedProps,
        public string $cancelUrl,
        public bool $hasPassword,
        public bool $hasRecovery,
        public array $providers,
        public string $url,
        public mixed $passkeyOptions = Absent::Property,
        public string|Absent|null $provider = Absent::Property,
        public string|Absent|null $resendUrl = Absent::Property,
    ) {}
}
