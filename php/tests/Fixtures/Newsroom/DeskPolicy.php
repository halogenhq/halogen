<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Illuminate\Auth\Access\Response;
use Illuminate\Database\Eloquent\Model;

final class DeskPolicy
{
    public function viewAny(Editor $user): bool
    {
        return $user->role !== 'stringer';
    }

    public function annotate(Editor $user): bool
    {
        return $user->role === 'chief';
    }

    public function revokeAiAccess(Editor $user, Editor $member): bool
    {
        return $user->role === 'chief';
    }

    public function create(Editor $user): Response
    {
        return $this->update($user);
    }

    public function update(Editor $user, ?Model $record = null): Response
    {
        return $user->role === 'proofreader' ? Response::deny('Proofreaders change nothing.') : Response::allow();
    }

    public function delete(Editor $user, Model $record): Response
    {
        return $this->update($user);
    }

    public function reorder(): bool
    {
        return true;
    }
}
