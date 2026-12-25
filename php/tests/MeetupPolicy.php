<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

final class MeetupPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Meetup $meetup): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return $user->name === 'Ada';
    }

    public function update(Member $user, Meetup $meetup): bool
    {
        return $user->name === 'Ada';
    }

    public function delete(Member $user, Meetup $meetup): bool
    {
        return $user->name === 'Ada';
    }
}
