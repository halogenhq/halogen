<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Tests\Fixtures\Newsroom\Editor;

/** A proofreader reads, and the chief alone deletes for good. */
final class ExercisePolicy
{
    public function viewAny(Editor $user): bool
    {
        return true;
    }

    public function view(Editor $user, Exercise $exercise): bool
    {
        return true;
    }

    public function create(Editor $user): bool
    {
        return true;
    }

    public function update(Editor $user, Exercise $exercise): bool
    {
        return $user->role !== 'proofreader';
    }

    public function delete(Editor $user, Exercise $exercise): bool
    {
        return $user->role !== 'proofreader';
    }

    public function restore(Editor $user, Exercise $exercise): bool
    {
        return $user->role !== 'proofreader';
    }

    public function forceDelete(Editor $user, Exercise $exercise): bool
    {
        return $user->role === 'chief';
    }
}
