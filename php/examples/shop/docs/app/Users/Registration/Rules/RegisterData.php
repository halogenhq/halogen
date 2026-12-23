<?php

declare(strict_types=1);

namespace Docs\Users\Registration\Rules;

// #region users-and-access/registration/4
use Halogen\Action\Input;

final readonly class RegisterData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
        public bool $accepts_rules = false,
    ) {}
}
// #endregion users-and-access/registration/4
