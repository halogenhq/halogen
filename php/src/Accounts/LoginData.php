<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use SensitiveParameter;

/** What a guest sent, whatever the panel's `loginField()` calls the login. */
final readonly class LoginData implements Input
{
    public function __construct(
        public string $login,
        #[SensitiveParameter] public string $password,
        public bool $remember = false,
    ) {}
}
