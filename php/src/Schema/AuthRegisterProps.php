<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AuthRegisterProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public Form $form,
        public string $loginUrl,
        public string $url,
    ) {}
}
