<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Lounge\Greet;
use Halogen\Tests\Fixtures\Lounge\LoungePanelProvider;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\Fixtures\Lounge\ProfilePage;
use Halogen\Tests\Fixtures\Policies\UserPolicy;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Sleep;
use Inertia\ServiceProvider;

/** A panel whose users look after their own accounts. */
abstract class LoungeTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Sleep::fake();
        Storage::fake('local');
        [Greet::$runs, LoungePanelProvider::$deleted, ProfilePage::$fails] = [0, [], false];
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true, 'auth.providers.users.model' => Patron::class, 'inertia.testing.ensure_pages_exist' => false]);
        Gate::policy(Patron::class, UserPolicy::class);
        Gate::define('open-lounge', fn (Patron $user): bool => $user->role !== 'barred');
        Gate::define('greet', fn (Patron $user): bool => $user->role !== 'mute');
        Gate::define('close-account', fn (Patron $user): Response => $user->role === 'staff' ? Response::deny('An admin closes a staff account.') : Response::allow());
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, LoungePanelProvider::class];
    }
}
