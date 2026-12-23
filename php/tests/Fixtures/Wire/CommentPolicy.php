<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;

final class CommentPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Comment $comment): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $user->role === 'proofreader' ? Response::deny('Proofreaders write no comments.') : Response::allow();
    }

    public function update(User $user, Comment $comment): Response
    {
        return $this->create($user);
    }

    public function delete(User $user, Comment $comment): Response
    {
        return $this->create($user);
    }
}
