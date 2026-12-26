<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthMultiFactorChallengeProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /** @param  list<MultiFactorChallengeProvider>  $providers */
    public function __construct(
        public SharedProps $sharedProps,
        public bool $hasRecovery,
        public bool $isLoggedIn,
        public string $loginUrl,
        public string $provider,
        public array $providers,
        public string $url,
        public mixed $passkeyOptions = Absent::Property,
        public string|Absent|null $resendUrl = Absent::Property,
    ) {}
}
