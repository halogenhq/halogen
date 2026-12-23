<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\AgendaItem;
use App\Models\User;
use Illuminate\Auth\Access\Response;

/** The programme is the editors': moderators run a meetup's logistics but not its agenda. */
final class AgendaItemPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->programmes($user);
    }

    public function update(User $user, AgendaItem $item): Response
    {
        return $this->programmes($user);
    }

    public function delete(User $user, AgendaItem $item): Response
    {
        return $item->confirmed
            ? Response::deny(__("A confirmed slot can't be removed, only rescheduled."))
            : $this->programmes($user);
    }

    private function programmes(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('The editors set the programme.'));
    }
}
