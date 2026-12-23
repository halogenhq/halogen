<?php

declare(strict_types=1);

namespace Docs\Users\Registration;

// #region users-and-access/registration/2
use Halogen\Action\Input;

final readonly class RegisterData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
    ) {}
}
// #endregion users-and-access/registration/2
