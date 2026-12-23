<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;

final class FlyerPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Flyer $flyer): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return $user->role === 'admin';
    }

    public function update(User $user, Flyer $flyer): bool
    {
        return $user->role === 'admin';
    }

    public function delete(User $user, Flyer $flyer): Response
    {
        return $user->role === 'admin' && $flyer->copies < 900 ? Response::allow() : Response::deny('It is in print.');
    }
}
