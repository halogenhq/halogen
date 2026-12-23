<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Models\User;

final class RevokesAiAccess
{
    // #region users-and-access/policies/revoke-ai-access
    public function revokeAiAccess(User $user, User $member): bool
    {
        return $user->isAdmin();
    }
    // #endregion users-and-access/policies/revoke-ai-access
}
