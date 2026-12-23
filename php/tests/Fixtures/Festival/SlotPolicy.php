<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Tests\Fixtures\Models\User;

/** An editor plans the slots, a proofreader reads them, and a confirmed one stays. */
final class SlotPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Slot $slot): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return $user->role !== 'proofreader';
    }

    public function update(User $user, Slot $slot): bool
    {
        return $user->role !== 'proofreader';
    }

    public function delete(User $user, Slot $slot): bool
    {
        return ! $slot->confirmed;
    }

    public function assignRoom(User $user): bool
    {
        return $user->role === 'admin';
    }
}
