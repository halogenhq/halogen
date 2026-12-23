<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Meetup;
use App\Models\User;
use App\Models\Venue;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;

final class VenuePolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Venue $venue): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->books($user);
    }

    public function update(User $user, Venue $venue): Response
    {
        return $this->books($user);
    }

    public function delete(User $user, Venue $venue): Response
    {
        return $this->books($user);
    }

    public function viewDetails(User $user): bool
    {
        return $user->role === Role::Admin || $user->role === Role::Moderator;
    }

    /** The meetup that they plan there is the organiser's to create. */
    public function scheduleMeetup(User $user, Venue $venue): Response
    {
        return Gate::forUser($user)->inspect('create', Meetup::class);
    }

    private function books(User $user): Response
    {
        return $user->role->canModerate()
            ? Response::allow()
            : Response::deny(__('The community team books venues.'));
    }
}
