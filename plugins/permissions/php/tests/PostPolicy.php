<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

/** Its author alone edits a post, and nobody deletes a published one. */
final class PostPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Post $post): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user, Post $post): bool
    {
        return $post->member_id === $user->id;
    }

    public function delete(Member $user, Post $post): bool
    {
        return ! $post->published;
    }
}
