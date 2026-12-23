<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Bureau;

use Halogen\Tests\Fixtures\Models\User;

final class DispatchPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return $user->role !== 'viewer';
    }

    public function view(User $user, Dispatch $dispatch): bool
    {
        return in_array($user->role, ['admin', 'viewer'], true);
    }

    public function update(User $user, Dispatch $dispatch): bool
    {
        return in_array($user->role, ['admin', 'editor'], true);
    }

    public function delete(User $user, Dispatch $dispatch): bool
    {
        return $user->role === 'admin';
    }

    public function restore(User $user, Dispatch $dispatch): bool
    {
        return $user->role === 'admin';
    }

    public function discuss(User $user, Dispatch $dispatch): bool
    {
        return $user->role !== 'viewer';
    }

    public function moderateDiscussion(User $user, Dispatch $dispatch): bool
    {
        return $user->role === 'admin';
    }
}
