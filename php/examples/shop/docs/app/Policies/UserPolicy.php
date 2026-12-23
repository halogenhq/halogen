<?php

declare(strict_types=1);

namespace Docs\Policies;

// #region resources/labels-and-urls/1
use App\Enums\Role;
use App\Models\User;

final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role === Role::Admin;
    }

    public function create(User $user): bool
    {
        return $user->role === Role::Admin;
    }

    public function update(User $user, User $member): bool
    {
        return $user->role === Role::Admin;
    }

    public function delete(User $user, User $member): bool
    {
        return $user->role === Role::Admin && $user->isNot($member);
    }
}
// #endregion resources/labels-and-urls/1
