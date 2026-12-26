<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\User;
use Illuminate\Auth\Access\Response;
use Spatie\Tags\Tag;

/** The editors keep the meetups' topics, as they keep the posts' tags. The community team chooses among them. */
final class TopicPolicy
{
    public function viewAny(User $user): Response
    {
        return $this->names($user);
    }

    public function create(User $user): Response
    {
        return $this->names($user);
    }

    public function update(User $user, Tag $topic): Response
    {
        return $this->names($user);
    }

    public function delete(User $user, Tag $topic): Response
    {
        return $this->names($user);
    }

    public function reorder(User $user): Response
    {
        return $this->names($user);
    }

    private function names(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('The editors name the topics.'));
    }
}
