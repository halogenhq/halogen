<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Tag;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class TagPolicy
{
    public function viewAny(User $user): Response
    {
        return $user->role !== Role::Contributor
            ? Response::allow()
            : Response::deny(__('An editor tags your posts.'));
    }

    public function create(User $user): Response
    {
        return $this->edits($user);
    }

    public function update(User $user, Tag $tag): Response
    {
        return $this->edits($user);
    }

    public function delete(User $user, Tag $tag): Response
    {
        return $this->edits($user);
    }

    private function edits(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__('The editors curate the tags.'));
    }
}
