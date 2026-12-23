<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Tests\Fixtures\Models\User;

final class RepairPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Repair $repair): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Repair $repair): bool
    {
        return $repair->title !== 'Sealed';
    }

    public function delete(User $user, Repair $repair): bool
    {
        return true;
    }

    public function seeCode(User $user): bool
    {
        return $user->role === 'admin';
    }

    public function lookOnly(User $user): bool
    {
        return $user->role === 'writer';
    }

    public function reorder(User $user): bool
    {
        return $user->role !== 'writer';
    }

    public function shareViews(User $user): bool
    {
        return $user->role === 'admin';
    }
}
