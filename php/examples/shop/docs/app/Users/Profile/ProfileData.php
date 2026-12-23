<?php

declare(strict_types=1);

namespace Docs\Users\Profile;

// #region users-and-access/profile/profile-page
use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(public string $name) {}
}
// #endregion users-and-access/profile/profile-page
