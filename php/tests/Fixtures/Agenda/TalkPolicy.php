<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Tests\Fixtures\Models\User;

final class TalkPolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function create(): bool
    {
        return true;
    }

    public function update(): bool
    {
        return true;
    }

    public function delete(): bool
    {
        return true;
    }

    /** The fee of an expert's talk is the admin's alone. */
    public function pay(User $user, Talk $talk): bool
    {
        return $user->role === 'admin' || $talk->level === Level::Basic;
    }

    public function sponsor(User $user): bool
    {
        return $user->role === 'admin';
    }
}
