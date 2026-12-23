<?php

declare(strict_types=1);

namespace Docs\CustomPages\Settings;

// #region panels/pages/1
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('change-settings', fn (User $user): Response => $user->isAdmin()
            ? Response::allow()
            : Response::deny("Only an admin changes the store's settings."));
    }
}
// #endregion panels/pages/1
