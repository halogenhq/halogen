<?php

declare(strict_types=1);

namespace Docs\Users\Team;

// #region users-and-access/index/panel-access-1
use App\Enums\Role;
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-panel', fn (User $user): bool => in_array($user->role, [Role::Admin, Role::Staff], true));
    }
}
// #endregion users-and-access/index/panel-access-1
