<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthResetPasswordProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public string $email,
        public Form $form,
        public bool $isExpired,
        public string $requestPasswordResetUrl,
        public string $token,
        public string $url,
    ) {}
}
