<?php

declare(strict_types=1);

namespace Halogen\Health;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckHealth
{
    public static function make(): Health
    {
        Gate::define('viewHealth', fn (Authenticatable $user): bool => true);
        Gate::define('runHealthChecks', fn (Authenticatable $user): bool => true);

        return Health::make();
    }
}
