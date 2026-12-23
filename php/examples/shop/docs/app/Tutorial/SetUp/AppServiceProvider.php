<?php

declare(strict_types=1);

namespace Docs\Tutorial\SetUp;

// #region getting-started/tutorial/set-up-8
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-panel', fn (User $user): bool => true);
    }
}
// #endregion getting-started/tutorial/set-up-8
