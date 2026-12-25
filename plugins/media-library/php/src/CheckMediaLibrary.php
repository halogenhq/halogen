<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** The plugin that the plugin directory's check boots, and the policy of `Media` that an application registers. */
final class CheckMediaLibrary
{
    public static function make(): MediaLibrary
    {
        Gate::policy(Media::class, self::class);

        return MediaLibrary::make();
    }

    public function viewAny(Authenticatable $user): bool
    {
        return true;
    }

    public function view(Authenticatable $user, Media $media): bool
    {
        return true;
    }

    public function update(Authenticatable $user, Media $media): bool
    {
        return true;
    }

    public function delete(Authenticatable $user, Media $media): bool
    {
        return true;
    }
}
