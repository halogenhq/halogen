<?php

declare(strict_types=1);

namespace Docs\Policies;

use Illuminate\Contracts\Auth\Authenticatable;

/** Lets the team manage what a store has. */
final class StorePolicy
{
    public function viewAny(Authenticatable $user): bool
    {
        return true;
    }

    public function create(Authenticatable $user): bool
    {
        return true;
    }

    public function update(Authenticatable $user): bool
    {
        return true;
    }

    public function delete(Authenticatable $user): bool
    {
        return true;
    }
}
