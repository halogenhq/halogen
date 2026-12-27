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
        return $user->name !== 'Chi' || ! str_starts_with($meetup->title, 'Secret');
    }

    public function create(Member $user): bool
    {
        return $user->name === 'Ada';
    }

    public function update(Member $user, Meetup $meetup): bool
    {
        return in_array($user->name, ['Ada', 'Dan'], true);
    }

    public function delete(Member $user, Meetup $meetup): bool
    {
        return $user->name === 'Ada';
    }
}
