<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Tests\Fixtures\Newsroom\Editor;

/** An intern deletes what they can't restore, and the chief alone deletes for good. */
final class CoursePolicy
{
    public function viewAny(Editor $user): bool
    {
        return $user->role !== 'stringer';
    }

    public function view(Editor $user, Course $course): bool
    {
        return ! $course->secret || $user->role === 'chief';
    }

    public function create(Editor $user): bool
    {
        return $user->role !== 'proofreader';
    }

    public function update(Editor $user, Course $course): bool
    {
        return $user->role !== 'proofreader' && $this->view($user, $course);
    }

    public function audit(Editor $user): bool
    {
        return $user->role === 'chief';
    }

    public function reorder(Editor $user): bool
    {
        return $user->role === 'chief';
    }

    public function delete(Editor $user, Course $course): bool
    {
        return $this->update($user, $course);
    }

    public function restore(Editor $user, Course $course): bool
    {
        return in_array($user->role, ['editor', 'chief'], true);
    }

    public function forceDelete(Editor $user, Course $course): bool
    {
        return $user->role === 'chief';
    }
}
