<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PasswordConfirmation extends WireObject
{
    /** @param  list<MultiFactorChallengeProvider>  $providers */
    public function __construct(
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
