<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckOperations
{
    public static function make(): Operations
    {
        Gate::define('viewOperations', fn (Authenticatable $user): bool => true);
        Gate::define('manageOperations', fn (Authenticatable $user): bool => true);

        return Operations::make();
    }
}
