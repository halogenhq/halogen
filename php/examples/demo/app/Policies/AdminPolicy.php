<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\User;

final class AdminPolicy
{
    public function viewPanel(User $user): bool
    {
        // The panel has no page yet that asks an invitee to verify their address.
        return $user->hasVerifiedEmail();
    }
}
