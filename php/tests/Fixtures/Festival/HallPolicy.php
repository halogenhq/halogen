<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Tests\Fixtures\Models\User;

/** An editor books the halls, a proofreader reads them, and a stringer doesn't know of them. */
final class HallPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Hall $hall): bool
    {
        return $user->role !== 'stringer';
    }

    public function create(User $user): bool
    {
        return in_array($user->role, ['admin', 'editor'], true);
    }

    public function update(User $user, Hall $hall): bool
    {
        return in_array($user->role, ['admin', 'editor'], true);
    }

    public function delete(User $user, Hall $hall): bool
    {
        return false;
    }

    public function open(User $user, Hall $hall): bool
    {
        return $user->role === 'admin';
    }
}
