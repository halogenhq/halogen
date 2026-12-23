<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/index/write-a-widget-5
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-revenue', fn (User $user): bool => $user->isAdmin());
    }
}
// #endregion widgets/index/write-a-widget-5
