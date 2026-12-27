<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Spatie\MediaLibrary\MediaCollections\Models\Media;

final class MediaPolicy
{
    public function viewAny(Member $user): bool
    {
        return in_array($user->name, ['Ada', 'Chi'], true);
    }

    public function view(Member $user, Media $media): bool
    {
        return in_array($user->name, ['Ada', 'Chi'], true) && ! str_starts_with($media->name, 'Sealed');
    }

    public function update(Member $user, Media $media): bool
    {
        return $user->name === 'Ada';
    }

    public function delete(Member $user, Media $media): bool
    {
        return $user->name === 'Ada';
    }
}
