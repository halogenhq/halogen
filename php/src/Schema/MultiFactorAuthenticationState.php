<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MultiFactorAuthenticationState extends WireObject
{
    /**
     * @param  list<RegisteredPasskey>|Absent  $passkeys
     * @param  list<MultiFactorAuthenticationProviderState>|Absent  $providers
     */
    public function __construct(
        public string $confirmUrl,
        public bool $isRequired,
        public AppAuthenticationState|Absent $app = Absent::Property,
        public EmailAuthenticationState|Absent $email = Absent::Property,
        public array|Absent $passkeys = Absent::Property,
        public array|Absent $providers = Absent::Property,
    ) {}
}
