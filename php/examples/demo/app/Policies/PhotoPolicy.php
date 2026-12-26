<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\User;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** The community team sees the photos that it adds to the meetups, and the editors rename and delete them. */
final class PhotoPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role->canModerate();
    }

    public function view(User $user, Media $photo): bool
    {
        return $user->role->canModerate();
    }

    public function update(User $user, Media $photo): bool
    {
        return $user->role->canEdit();
    }

    public function delete(User $user, Media $photo): bool
    {
        return $user->role->canEdit();
    }
}
