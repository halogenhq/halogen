<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Providers;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('see-stock', fn (User $user): bool => $user->role === 'admin');
        Gate::define('open-admin', fn (User $user): Response => $user->role === 'reader' ? Response::deny('Readers stay on the site.') : Response::allow());
    }
}
