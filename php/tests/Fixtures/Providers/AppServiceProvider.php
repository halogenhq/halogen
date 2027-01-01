<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Providers;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\ParallelTesting;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        // The processes share Testbench's application, where one would delete the panel cache that another reads.
        ParallelTesting::setUpTestCase(function (string $token): void {
            $bootstrap = storage_path("framework/testing/bootstrap_test_{$token}");
            File::ensureDirectoryExists("{$bootstrap}/cache");
            app()->useBootstrapPath($bootstrap);
        });
        Gate::define('export-ledger', fn (User $user): bool => in_array($user->role, ['admin', 'owner'], true));
        Gate::define('see-stock', fn (User $user): bool => $user->role === 'admin');
        Gate::define('open-admin', fn (User $user): Response => $user->role === 'reader' ? Response::deny('Readers stay on the site.') : Response::allow());
    }
}
