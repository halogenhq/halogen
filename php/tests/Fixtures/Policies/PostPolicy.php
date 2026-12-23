<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Policies;

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;

final class PostPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role !== 'guest-writer';
    }

    public function view(User $user, Post $post): bool
    {
        return true;
    }

    public function viewActivity(User $user, Post $post): bool
    {
        return $user->role !== 'freelancer';
    }

    public function create(User $user): Response
    {
        return $user->role === 'proofreader' ? Response::deny('Proofreaders write no posts.') : Response::allow();
    }

    public function update(User $user, Post $post): Response
    {
        return $user->role === 'proofreader' ? Response::deny('Proofreaders change no posts.') : Response::allow();
    }

    public function delete(User $user, Post $post): Response
    {
        return $user->role === 'admin' ? Response::allow() : Response::deny('Only an admin deletes posts.');
    }

    public function publish(User $user, Post $post): Response
    {
        return $user->role === 'proofreader' ? Response::deny('Proofreaders publish no posts.') : Response::allow();
    }

    public function replicate(User $user, Post $post): Response
    {
        return $post->featured ? Response::deny('A featured post has no copy.') : Response::allow();
    }

    public function viewFee(User $user, Post $post): bool
    {
        return $user->role === 'admin' || $post->author_id === $user->id;
    }

    public function feature(User $user): bool
    {
        return $user->role === 'admin';
    }
}
