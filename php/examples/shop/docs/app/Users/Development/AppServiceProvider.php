<?php

declare(strict_types=1);

namespace Docs\Users\Development;

// #region users-and-access/index/panel-access-4
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-panel', fn (User $user): bool => $this->app->environment('local', 'testing')
            && $user->email_verified_at !== null);
    }
}
// #endregion users-and-access/index/panel-access-4
