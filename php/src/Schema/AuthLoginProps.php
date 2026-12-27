<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthLoginProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /** @param  list<SocialLoginProvider>|Absent  $socialProviders */
    public function __construct(
        public SharedProps $sharedProps,
        public Form|Absent $form = Absent::Property,
        public int|Absent $idleTimeout = Absent::Property,
        public string|Absent|null $passkeyLoginUrl = Absent::Property,
        public string|Absent|null $registrationUrl = Absent::Property,
        public string|Absent|null $requestPasswordResetUrl = Absent::Property,
        public array|Absent $socialProviders = Absent::Property,
        public string|Absent $url = Absent::Property,
    ) {}
}
