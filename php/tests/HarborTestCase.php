<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Harbor\HarborPanelProvider;
use Halogen\Tests\Fixtures\Harbor\Tides;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Gate;
use Inertia\ServiceProvider;

/** A panel whose piers draw their figures, and whose boats peek at their pier. */
abstract class HarborTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Tides::$asked = [];
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true, 'inertia.testing.ensure_pages_exist' => false]);
        Gate::define('open-harbor', fn (User $user): bool => true);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, HarborPanelProvider::class];
    }
}
