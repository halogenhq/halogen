<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckFeatureFlags
{
    public static function make(): FeatureFlags
    {
        Gate::define('viewFeatureFlags', fn (Authenticatable $user): bool => true);
        Gate::define('manageFeatureFlags', fn (Authenticatable $user): bool => true);

        return FeatureFlags::make();
    }
}
