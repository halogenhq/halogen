<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;

final readonly class PasswordResetRequest implements Input
{
    public function __construct(public string $email) {}
}
