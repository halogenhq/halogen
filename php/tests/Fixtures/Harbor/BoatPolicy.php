<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Tests\Fixtures\Models\User;

final class BoatPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role !== 'visitor';
    }

    public function view(User $user, Boat $boat): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return false;
    }

    public function update(User $user, Boat $boat): bool
    {
        return false;
    }

    public function delete(User $user, Boat $boat): bool
    {
        return false;
    }
}
