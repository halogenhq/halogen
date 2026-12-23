<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Tests\Fixtures\Models\User;

/** An editor changes every record, and views those that aren't secret. */
final class ArchivePolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Paper|Binder $record): bool
    {
        return ! $record->secret || $user->role === 'admin';
    }

    public function create(User $user): bool
    {
        return $user->role !== 'proofreader';
    }

    public function update(User $user, Paper|Binder $record): bool
    {
        return $user->role !== 'proofreader';
    }

    public function delete(User $user, Paper|Binder $record): bool
    {
        return true;
    }

    public function publicize(User $user): bool
    {
        return $user->role === 'admin';
    }
}
