<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Tests\Fixtures\Newsroom\Editor;

final class LessonPolicy
{
    public function viewAny(Editor $user): bool
    {
        return true;
    }

    public function create(Editor $user): bool
    {
        return $user->role !== 'proofreader';
    }

    public function update(Editor $user, Lesson $lesson): bool
    {
        return $user->role !== 'proofreader';
    }

    public function reorder(Editor $user): bool
    {
        return $user->role !== 'proofreader';
    }

    public function delete(Editor $user, Lesson $lesson): bool
    {
        return $user->role !== 'proofreader';
    }
}
