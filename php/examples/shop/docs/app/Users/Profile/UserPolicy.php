<?php

declare(strict_types=1);

namespace Docs\Users\Profile;

// #region users-and-access/profile/delete-account-panel
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class UserPolicy
{
    public function deleteOwnAccount(User $user): Response
    {
        return $user->isAdmin()
            ? Response::deny('Ask another admin to close your account.')
            : Response::allow();
    }
}
// #endregion users-and-access/profile/delete-account-panel
