<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

final class VenuePolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Venue $venue): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user, Venue $venue): bool
    {
        return true;
    }

    public function delete(Member $user, Venue $venue): bool
    {
        return true;
    }

    public function moveGate(Member $user): bool
    {
        return $user->name === 'Ada';
    }
}
