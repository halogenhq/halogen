<?php

declare(strict_types=1);

namespace Docs\Users\Factors;

// #region users-and-access/mfa/2
use Halogen\Accounts\MultiFactorAuthenticatable;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

final class User extends Authenticatable
{
    use MultiFactorAuthenticatable, Notifiable;
}
// #endregion users-and-access/mfa/2
