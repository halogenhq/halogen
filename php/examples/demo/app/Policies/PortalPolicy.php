<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;

/** What the magazine's writers may do in their portal. The editors, the community team and the board work in /admin. */
final class PortalPolicy
{
    public function viewPortal(User $user): Response
    {
        return $user->role->isWriter() ? Response::allow() : Response::deny(__("The portal is for the magazine's writers."));
    }

    public function deleteOwnAccount(User $user): Response
    {
        return $user->role === Role::Contributor ? Response::allow() : Response::deny(__('An admin closes a staff account from the Staff list.'));
    }
}
