<?php

declare(strict_types=1);

namespace Tests\Releases;

use App\Models\User;

final class ReleasePolicy
{
    public function viewAny(User $user): bool
    {
        return $user->isAdmin();
    }

    public function view(User $user, Release $release): bool
    {
        return $user->isAdmin();
    }

    public function create(User $user): bool
    {
        return false;
    }

    public function update(User $user, Release $release): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Release $release): bool
    {
        return false;
    }
}
