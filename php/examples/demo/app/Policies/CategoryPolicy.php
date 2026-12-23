<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class CategoryPolicy
{
    public function viewAny(User $user): Response
    {
        return $user->role !== Role::Contributor
            ? Response::allow()
            : Response::deny(__('An editor files your posts.'));
    }

    public function view(User $user, Category $category): bool
    {
        return $user->role !== Role::Contributor;
    }

    public function create(User $user): Response
    {
        return $this->edits($user);
    }

    public function update(User $user, Category $category): Response
    {
        return $this->edits($user);
    }

    public function delete(User $user, Category $category): Response
    {
        return $this->edits($user);
    }

    public function reorder(User $user): Response
    {
        return $this->edits($user);
    }

    private function edits(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__('The editors keep the sections.'));
    }
}
