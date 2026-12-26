<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class PermissionsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        Gate::policy(Roles::model(), RolePolicy::class);
    }
}
