<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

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
        return true;
    }

    public function update(Member $user, Meetup $meetup): bool
    {
        return true;
    }

    public function delete(Member $user, Meetup $meetup): bool
    {
        return true;
    }
}
