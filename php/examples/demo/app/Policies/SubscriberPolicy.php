<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Subscriber;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class SubscriberPolicy
{
    public function viewAny(User $user): Response
    {
        return $this->manages($user);
    }

    public function view(User $user, Subscriber $subscriber): bool
    {
        return $user->role->canModerate();
    }

    public function create(User $user): Response
    {
        return $this->manages($user);
    }

    public function update(User $user, Subscriber $subscriber): Response
    {
        return $this->manages($user);
    }

    public function delete(User $user, Subscriber $subscriber): Response
    {
        return $this->manages($user);
    }

    /** The list leaves the panel for the mailing service and the sponsors. */
    public function export(User $user): Response
    {
        return in_array($user->role, [Role::Admin, Role::Moderator], true)
            ? Response::allow()
            : Response::deny(__('Only admins and moderators export the mailing list.'));
    }

    private function manages(User $user): Response
    {
        return $user->role->canModerate()
            ? Response::allow()
            : Response::deny(__("Readers' addresses are private."));
    }
}
