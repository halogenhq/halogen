<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Tests\Fixtures\Models\User;

final class MechanicPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role !== 'writer';
    }

    public function view(User $user, Mechanic $mechanic): bool
    {
        return true;
    }
}
