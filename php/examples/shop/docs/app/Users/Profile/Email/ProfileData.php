<?php

declare(strict_types=1);

namespace Docs\Users\Profile\Email;

// #region users-and-access/profile/2
use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
    ) {}
}
// #endregion users-and-access/profile/2
