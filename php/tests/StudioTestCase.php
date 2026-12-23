<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Studio\StudioPanelProvider;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;

abstract class StudioTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        $app->usePublicPath(__DIR__.'/Fixtures/Studio/public');
        config(['app.debug' => true, 'inertia.testing.ensure_pages_exist' => false]);
        Gate::define('open-settings', fn (User $user): bool => in_array($user->role, ['admin', 'editor'], true));
        Gate::define('change-settings', fn (User $user): Response => $user->role === 'admin' ? Response::allow() : Response::deny('Only admins change the settings.'));
        Gate::define('see-fee', fn (User $user): bool => $user->role === 'owner');
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), StudioPanelProvider::class];
    }
}
