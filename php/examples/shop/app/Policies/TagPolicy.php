<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\Tag;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class TagPolicy
{
    use KeepsCatalog;

    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Tag $tag): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->keepsCatalog($user);
    }

    public function update(User $user, Tag $tag): Response
    {
        return $this->keepsCatalog($user);
    }

    public function delete(User $user, Tag $tag): Response
    {
        return $this->keepsCatalog($user);
    }
}
