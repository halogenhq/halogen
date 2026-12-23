<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use SensitiveParameter;

final readonly class ResetPasswordData implements Input
{
    public function __construct(
        public string $email,
        #[SensitiveParameter] public string $password,
        #[SensitiveParameter] public string $password_confirmation,
    ) {}
}
