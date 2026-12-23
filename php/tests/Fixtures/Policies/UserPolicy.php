<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Policies;

use Halogen\Tests\Fixtures\Models\User;

final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return ! in_array($user->role, ['guest-writer', 'freelancer'], true);
    }

    public function create(User $user): bool
    {
        return false;
    }

    public function update(User $user, User $other): bool
    {
        return $user->role === 'admin';
    }

    public function delete(User $user, User $other): bool
    {
        return false;
    }
}
