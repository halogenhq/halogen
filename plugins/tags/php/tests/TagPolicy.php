<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Spatie\Tags\Tag;

final class TagPolicy
{
    public function viewAny(Member $user): bool
    {
        return $user->name === 'Ada';
    }

    public function create(Member $user): bool
    {
        return in_array($user->name, ['Ada', 'Cleo'], true);
    }

    public function update(Member $user, Tag $tag): bool
    {
        return $user->name === 'Ada';
    }

    public function delete(Member $user, Tag $tag): bool
    {
        return $user->name === 'Ada';
    }

    public function reorder(Member $user): bool
    {
        return $user->name === 'Ada';
    }
}
