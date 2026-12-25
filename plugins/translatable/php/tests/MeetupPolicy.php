<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Illuminate\Foundation\Auth\User;

final class MeetupPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Meetup $meetup): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Meetup $meetup): bool
    {
        return true;
    }

    public function delete(User $user, Meetup $meetup): bool
    {
        return true;
    }
}
