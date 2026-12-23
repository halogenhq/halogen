<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Model;

final class FestivalPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Model $record): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Model $record): bool
    {
        return true;
    }

    public function delete(User $user, Model $record): bool
    {
        return true;
    }

    public function negotiate(User $user): bool
    {
        return $user->role === 'admin';
    }
}
