<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Harbour\BeaconPanelProvider;
use Halogen\Tests\Fixtures\Harbour\HarbourPanelProvider;
use Halogen\Tests\Fixtures\Harbour\PierPanelProvider;
use Halogen\Tests\Fixtures\Harbour\ProfilePage;
use Halogen\Tests\Fixtures\Harbour\Sailor;
use Halogen\Tests\Fixtures\Policies\UserPolicy;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Sleep;
use Inertia\ServiceProvider;
use Laravel\Socialite\SocialiteServiceProvider;

/** A panel whose users log in with their name or with GitHub, change their address by a link and act as one another. */
abstract class HarbourTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Sleep::fake();
        ProfilePage::$fails = false;
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config([
            'app.debug' => true, 'auth.providers.users.model' => Sailor::class, 'inertia.testing.ensure_pages_exist' => false,
            'services.github' => ['client_id' => 'harbour', 'client_secret' => 'tide', 'redirect' => null],
            'services.google' => ['client_id' => 'harbour', 'client_secret' => 'tide', 'redirect' => 'https://example.com/host'],
        ]);
        Gate::policy(Sailor::class, UserPolicy::class);
        Gate::define('enter-harbour', fn (Sailor $user): bool => $user->role !== 'barred');
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, SocialiteServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, HarbourPanelProvider::class, PierPanelProvider::class, BeaconPanelProvider::class];
    }
}
