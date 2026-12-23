<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Comment;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class CommentPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->moderates($user);
    }

    public function update(User $user, Comment $comment): Response
    {
        return $this->moderates($user);
    }

    public function delete(User $user, Comment $comment): Response
    {
        return $this->moderates($user);
    }

    public function restore(User $user, Comment $comment): bool
    {
        return $user->role->canEdit();
    }

    public function forceDelete(User $user, Comment $comment): bool
    {
        return $user->role === Role::Admin;
    }

    private function moderates(User $user): Response
    {
        return $user->role->canModerate()
            ? Response::allow()
            : Response::deny(__('Only moderators and editors moderate comments.'));
    }
}
