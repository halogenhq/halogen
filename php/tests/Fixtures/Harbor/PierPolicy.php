<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Tests\Fixtures\Models\User;

final class PierPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Pier $pier): bool
    {
        return $pier->name !== 'Navy' || $user->role === 'admin';
    }

    public function viewBerths(User $user): bool
    {
        return $user->role === 'admin';
    }

    public function create(User $user): bool
    {
        return $user->role !== 'visitor';
    }

    public function update(User $user, Pier $pier): bool
    {
        return $user->role !== 'visitor';
    }

    public function delete(User $user, Pier $pier): bool
    {
        return $user->role === 'admin';
    }
}
