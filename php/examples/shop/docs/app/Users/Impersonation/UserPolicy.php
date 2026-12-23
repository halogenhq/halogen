<?php

declare(strict_types=1);

namespace Docs\Users\Impersonation;

// #region users-and-access/impersonation/2
use App\Models\User;

/** Admins look after the team, whose members join and leave elsewhere. */
final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->isAdmin();
    }

    public function view(User $user, User $member): bool
    {
        return $user->isAdmin();
    }

    public function create(User $user): bool
    {
        return false;
    }

    public function update(User $user, User $member): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, User $member): bool
    {
        return false;
    }
}
// #endregion users-and-access/impersonation/2
