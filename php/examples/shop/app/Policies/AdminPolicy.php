<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\User;

final class AdminPolicy
{
    public function viewPanel(User $user): bool
    {
        return true;
    }
}
