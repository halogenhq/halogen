<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\User;

final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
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

    // #region integrations/access/7
    /** Admins end any colleague's tokens, such as a forgotten one of someone who left. */
    public function revokeAiAccess(User $user, User $member): bool
    {
        return $user->isAdmin();
    }
    // #endregion integrations/access/7
}
