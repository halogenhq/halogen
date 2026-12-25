<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckBackup
{
    public static function make(): Backup
    {
        Gate::define('viewBackups', fn (Authenticatable $user): bool => true);
        Gate::define('manageBackups', fn (Authenticatable $user): bool => true);
        Gate::define('downloadBackups', fn (Authenticatable $user): bool => true);

        // Under the 90 seconds of `retry_after` in Laravel's skeleton.
        return Backup::make()->timeout(60);
    }
}
