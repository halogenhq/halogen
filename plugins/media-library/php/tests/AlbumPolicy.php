<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

final class AlbumPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Album $album): bool
    {
        return true;
    }

    public function update(Member $user, Album $album): bool
    {
        return $user->name === 'Ada';
    }
}
