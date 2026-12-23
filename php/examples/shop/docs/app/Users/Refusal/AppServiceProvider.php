<?php

declare(strict_types=1);

namespace Docs\Users\Refusal;

// #region users-and-access/index/panel-access-3
use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-panel', fn (User $user): Response => $user->role === Role::Admin
            ? Response::allow()
            : Response::deny('Only an admin may use this panel.'));
    }
}
// #endregion users-and-access/index/panel-access-3
