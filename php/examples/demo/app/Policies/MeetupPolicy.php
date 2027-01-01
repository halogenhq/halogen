<?php

declare(strict_types=1);

namespace App\Policies;

use App\Admin\RoomReturn;
use App\Models\Meetup;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class MeetupPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->organises($user);
    }

    public function update(User $user, Meetup $meetup): Response
    {
        return $this->organises($user);
    }

    /** Next month's meetup follows one that went ahead. */
    public function replicate(User $user, Meetup $meetup): bool
    {
        return $meetup->cancelled_at === null;
    }

    public function delete(User $user, Meetup $meetup): Response
    {
        $refused = $this->organises($user);

        return match (true) {
            $refused->denied() => $refused,
            $meetup->agendaItems()->where('confirmed', true)->exists() => Response::deny(__("Its agenda has a confirmed slot, which can't be removed, only rescheduled")),
            ! $user->role->canEdit() && $meetup->agendaItems()->exists() => Response::deny(__('The editors set the programme: they clear its agenda first')),
            default => Response::allow(),
        };
    }

    public function setProgramme(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('The editors set the programme'));
    }

    /** The caretaker signs once. */
    public function handBackRoom(User $user, Meetup $meetup): Response
    {
        $refused = $this->organises($user);

        return match (true) {
            $refused->denied() => $refused,
            RoomReturn::signature()->isSigned($meetup) => Response::deny(__('The venue has its room back')),
            default => Response::allow(),
        };
    }

    /** A caretaker's signature stands. The editors clear one that was given for the wrong evening. */
    public function clearRoomReturn(User $user, Meetup $meetup): bool
    {
        return $user->role->canEdit();
    }

    private function organises(User $user): Response
    {
        return $user->role->canModerate()
            ? Response::allow()
            : Response::deny(__('The community team organises meetups'));
    }
}
