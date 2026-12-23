<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Models\User;

/** Lets the team manage what a store has. */
final class StorePolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user): bool
    {
        return true;
    }

    public function delete(User $user): bool
    {
        return true;
    }
}
